//! The only code that can put current on the electrodes.
//!
//! TIM1 runs in one-pulse mode and shapes the whole biphasic pulse by itself:
//! once started, neither a slow interrupt nor a crash can stretch a phase.
//!
//! ```text
//!  CNT  0 | 1 ........ 1+w | gap | 2+w+gap ... 2+2w+gap | 0 (stopped)
//!  PA8    |######## + #####|     |                       |
//!  PA9    |                |     |######### - ###########|
//! ```
//!
//! Channel 5 gates channel 1 while CNT = 0, so a stopped timer means both
//! switches are off. PB12 is the timer's break input: a trip kills the outputs
//! in hardware. On board 0.4 a rising edge of the range switch (PA10) does the
//! same from an interrupt: moved during a pulse, it would triple the current.
use crate::board;
use bioreso_core::{analog::{self, Scale}, board::{SENSORY, STRONG}, limits, Pulse, Sample, Sense};
use embassy_stm32::{
    adc::{Adc, AdcChannel, AnyAdcChannel, SampleTime},
    dac::{DacChannel, Value},
    interrupt::{self, InterruptExt, Priority},
    gpio::{AfType, Flex, Input, Level, Output, OutputType, Pull, Speed},
    mode::Blocking,
    pac::{self, timer::vals},
    peripherals::{ADC1, ADC2},
};
use core::sync::atomic::{AtomicBool, Ordering};
use embassy_time::{block_for, Duration, Instant};

const T: pac::timer::TimAdv = pac::TIM1;
/// Fast enough for a 50 µs phase, slow enough for the 11.5 kΩ dividers.
const SAMPLE: SampleTime = SampleTime::CYCLES47_5;
/// Regulator settling before the first phase. It also lets the display and SD
/// buses fall silent: they are fed byte by byte from the main thread, which is
/// suspended here, so nothing is clocked out while the skin is measured.
const SETTLE_US: u64 = 30;
/// Head start for three conversions, so that they finish inside the phase.
const LEAD_US: u16 = 14;

/// The range switch cut the outputs off; `sense` reports it and re-arms.
static SWITCHED: AtomicBool = AtomicBool::new(false);
const RANGE_LINE: usize = 10;

fn cut() {
    T.bdtr().modify(|w| w.set_moe(false));
    SWITCHED.store(true, Ordering::Release);
}

/// The switch opens its PA10 contact before it bridges R63, so this runs while
/// the old range still holds.
#[embassy_stm32::interrupt]
unsafe fn EXTI15_10() {
    cut();
    pac::EXTI.pr(0).write(|w| w.set_line(RANGE_LINE, true));
}

/// Above every other interrupt of ours, including the one that emits pulses.
fn watch_range() {
    pac::SYSCFG.exticr(RANGE_LINE / 4).modify(|w| w.set_exti(RANGE_LINE % 4, 0)); // port A
    pac::EXTI.rtsr(0).modify(|w| w.set_line(RANGE_LINE, true));
    pac::EXTI.pr(0).write(|w| w.set_line(RANGE_LINE, true));
    pac::EXTI.imr(0).modify(|w| w.set_line(RANGE_LINE, true));
    interrupt::EXTI15_10.set_priority(Priority::P0);
    // Safe: the handler touches only the timer's registers and an atomic.
    unsafe { interrupt::EXTI15_10.enable() };
}

pub struct Stage {
    dac: DacChannel<'static, Blocking>,
    adc1: Adc<'static, ADC1>,
    adc2: Adc<'static, ADC2>,
    current: AnyAdcChannel<'static, ADC1>,
    battery: AnyAdcChannel<'static, ADC1>,
    b: AnyAdcChannel<'static, ADC1>,
    a: AnyAdcChannel<'static, ADC2>,
    rail: AnyAdcChannel<'static, ADC2>,
    usb: AnyAdcChannel<'static, ADC2>,
    alive: Output<'static>,
    relay: Output<'static>,
    trip: Flex<'static>,
    muscle: Option<AnyAdcChannel<'static, ADC1>>,
    range: Option<Input<'static>>,
    _tim: embassy_stm32::Peri<'static, embassy_stm32::peripherals::TIM1>,
    _phases: [Flex<'static>; 2],
}

impl Stage {
    pub fn new(p: board::Output) -> Stage {
        let mut plus = Flex::new(p.plus);
        let mut minus = Flex::new(p.minus);
        for pin in [&mut plus, &mut minus] {
            pin.set_low();
            pin.set_as_output(Speed::Low);
        }

        embassy_stm32::rcc::enable_and_reset::<embassy_stm32::peripherals::TIM1>();
        let clock = embassy_stm32::rcc::frequency::<embassy_stm32::peripherals::TIM1>().0;
        T.psc().write_value((clock / 1_000_000 - 1) as u16);
        T.cr1().write(|w| w.set_opm(true));
        T.ccmr_output(0).write(|w| {
            w.set_ocm(0, vals::Ocm::PWM_MODE1); // active while CNT < CCR1
            w.set_ocm(1, vals::Ocm::PWM_MODE2); // active while CNT >= CCR2
        });
        T.ccmr3().write(|w| w.set_ocm(0, vals::Ocm::PWM_MODE2)); // CNT >= 1
        T.ccr5().write(|w| {
            w.set_ccr(1);
            w.set_gc5c(0, vals::Gc5c::from_bits(1)); // channel 1 AND channel 5
        });
        T.ccr(0).write(|w| w.set_ccr(0));
        T.ccr(1).write(|w| w.set_ccr(u16::MAX));
        // Load the prescaler; the counter stays stopped at zero.
        T.egr().write(|w| w.set_ug(true));
        T.ccer().write(|w| {
            w.set_cce(0, true);
            w.set_cce(1, true);
            w.set_cce(4, true);
        });
        T.cr2().write(|_| {}); // idle state of both outputs: low

        let mut trip = Flex::new(p.trip);
        trip.set_as_af_unchecked(6, AfType::input(match board::TRIP_LEVEL {
            Level::High => Pull::Up,
            Level::Low => Pull::Down,
        }));
        T.bdtr().write(|w| {
            w.set_bke(0, true);
            w.set_bkp(0, match board::TRIP_LEVEL {
                Level::High => vals::Bkp::ACTIVE_HIGH,
                Level::Low => vals::Bkp::ACTIVE_LOW,
            });
            w.set_ossi(vals::Ossi::IDLE_LEVEL); // drive low, do not float, after a break
            w.set_ossr(vals::Ossr::IDLE_LEVEL);
            w.set_aoe(false); // never re-arm by itself
        });
        T.sr().modify(|w| w.set_bif(0, false));
        T.bdtr().modify(|w| w.set_moe(true));
        for pin in [&mut plus, &mut minus] {
            pin.set_as_af_unchecked(6, AfType::output(OutputType::PushPull, Speed::Low));
        }

        // A broken wire reads as the strong position, which keeps points off.
        let range = p.range.map(|r| Input::new(r, Pull::Up));
        if range.is_some() {
            // The pull-up needs a moment, or it would count as a move.
            block_for(Duration::from_micros(50));
            watch_range();
        }
        let mut dac = DacChannel::new_blocking(p.dac, p.level);
        dac.set(Value::Bit12Right(0));
        Stage {
            dac,
            adc1: Adc::new(p.adc_i, Default::default()),
            adc2: Adc::new(p.adc_v, Default::default()),
            current: p.current.degrade_adc(),
            battery: p.battery.degrade_adc(),
            b: p.electrode_b.degrade_adc(),
            a: p.electrode_a.degrade_adc(),
            rail: p.rail.degrade_adc(),
            usb: p.usb.degrade_adc(),
            alive: Output::new(p.alive, Level::Low, Speed::Low),
            relay: Output::new(p.relay, Level::Low, Speed::Low),
            trip,
            muscle: p.muscle.map(|m| m.degrade_adc()),
            range,
            _tim: p.tim,
            _phases: [plus, minus],
        }
    }

    /// The external cut-off removes the supply when this stops toggling.
    pub fn beat(&mut self) {
        self.alive.toggle();
    }

    /// Never called during a pulse: `emit` blocks until its pulse is over.
    pub fn connect(&mut self, electrodes: bool) {
        self.relay.set_level(if electrodes { Level::High } else { Level::Low });
    }

    fn strong(&self) -> bool { self.range.as_ref().is_some_and(|r| r.is_high()) }

    fn scale(&self) -> Scale { board::VERSION.scale(self.strong()) }

    /// One quick reading of the muscle amplifier, in converter counts.
    pub fn muscle(&mut self) -> Option<u16> {
        self.muscle.as_mut().map(|m| self.adc1.blocking_read(m, SAMPLE))
    }

    /// Takes note of a moved switch and lets the outputs work again. The engine
    /// ends the session on this same reading, before another pulse is asked for.
    fn rearm(&mut self) -> bool {
        cortex_m::interrupt::free(|_| {
            let moved = SWITCHED.swap(false, Ordering::AcqRel);
            // After a trip the outputs stay off, whatever the switch did.
            if moved && !T.sr().read().bif(0) && !T.cr1().read().cen() {
                T.bdtr().modify(|w| w.set_moe(true));
            }
            moved
        })
    }

    pub fn sense(&mut self) -> Sense {
        Sense {
            moved: self.rearm(),
            strong: self.strong(),
            battery_mv: analog::battery_mv(self.adc1.blocking_read(&mut self.battery, SAMPLE)),
            rail_mv: self.scale().rail_mv(self.adc2.blocking_read(&mut self.rail, SAMPLE)),
            usb: self.adc2.blocking_read(&mut self.usb, SAMPLE) > board::USB_COUNTS,
            // The break flag remembers a trip shorter than one loop.
            trip: self.trip.get_level() == board::TRIP_LEVEL || T.sr().read().bif(0),
        }
    }

    /// Emits one pulse and measures it. Blocks for its length, at most 0.7 ms.
    pub fn emit(&mut self, pulse: Pulse) -> Option<Sample> {
        // Limits were applied by the engine; apply them once more next to the
        // hardware, so that no future caller can get around them.
        let w = pulse.width_us().clamp(limits::MIN_WIDTH_US, limits::MAX_WIDTH_US);
        let strong = self.strong();
        let range = if strong && board::STRONG_RANGE_TESTED { STRONG } else { SENSORY };
        let ua = pulse.ua().min(range.ceiling_ua(w));
        let minus_at = 1 + w + board::VERSION.gap_us();
        let end = minus_at + w;
        if T.cr1().read().cen() || !T.bdtr().read().moe() {
            return None;
        }

        self.dac.set(Value::Bit12Right(board::VERSION.scale(strong).dac_code(ua)));
        block_for(Duration::from_micros(SETTLE_US));
        // Moved just now: the same DAC voltage would mean another current.
        if self.strong() != strong {
            self.dac.set(Value::Bit12Right(0));
            return None;
        }
        T.ccr(0).write(|r| r.set_ccr(1 + w));
        T.ccr(1).write(|r| r.set_ccr(minus_at));
        // The counter runs 0..=ARR, so phase two covers minus_at..end.
        T.arr().write(|r| r.set_arr(end - 1));
        T.cr1().modify(|r| r.set_cen(true));

        let sample = self.measure(w, minus_at, strong);
        let deadline = Instant::now() + Duration::from_micros(2 * end as u64);
        while T.cr1().read().cen() && Instant::now() < deadline {}
        self.dac.set(Value::Bit12Right(0));
        T.ccr(0).write(|r| r.set_ccr(0));
        sample
    }

    fn measure(&mut self, w: u16, minus_at: u16, strong: bool) -> Option<Sample> {
        reach(5)?;
        let i_early = self.current();
        let v_early = self.voltage(false);
        reach(1 + w - LEAD_US)?;
        let i_late = self.current();
        let v_late = self.voltage(false);
        // A reading taken after the phase would be worthless.
        if T.cnt().read().cnt() > 1 + w {
            return None;
        }
        // The interrupt should have caught this; look again before phase two.
        if self.strong() != strong {
            cut();
            return None;
        }
        reach(minus_at + w - LEAD_US)?;
        let i_minus = self.current();
        let v_minus = self.voltage(true);
        T.cr1().read().cen().then_some(Sample {
            i_plus_ua: (i_early + i_late) / 2,
            i_minus_ua: i_minus,
            v_early_mv: v_early,
            v_late_mv: v_late,
            v_minus_mv: v_minus,
        })
    }

    fn current(&mut self) -> u32 {
        self.scale().sense_ua(self.adc1.blocking_read(&mut self.current, SAMPLE))
    }

    fn voltage(&mut self, reversed: bool) -> u32 {
        let a = self.adc2.blocking_read(&mut self.a, SAMPLE);
        let b = self.adc1.blocking_read(&mut self.b, SAMPLE);
        self.scale().electrode_mv(if reversed { b.saturating_sub(a) } else { a.saturating_sub(b) })
    }
}

/// Waits for the pulse timer; gives up if it has stopped (a trip, or the end).
fn reach(count: u16) -> Option<()> {
    let deadline = Instant::now() + Duration::from_micros(1_000);
    while T.cnt().read().cnt() < count {
        if !T.cr1().read().cen() || Instant::now() > deadline {
            return None;
        }
    }
    Some(())
}

/// Last resort, callable from the panic handler.
pub fn kill() {
    T.bdtr().modify(|w| w.set_moe(false));
    T.cr1().modify(|w| w.set_cen(false));
    // PB6: let go of the electrodes.
    pac::GPIOB.bsrr().write(|w| w.set_br(6, true));
}
