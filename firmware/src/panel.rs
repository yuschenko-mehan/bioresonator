//! Buttons, encoder, piezo and LED, polled once per millisecond.
use crate::board;
use bioreso_core::{Button, Sound};
use embassy_stm32::{
    gpio::{Input, Level, Output, OutputType, Pull, Speed},
    peripherals::{TIM2, TIM4},
    time::hz,
    timer::{
        low_level::CountingMode,
        qei::{self, Qei},
        simple_pwm::{PwmPin, SimplePwm},
        Channel,
    },
};

const DEBOUNCE_MS: u8 = 15;
/// EC11 and KY-040 give four edges per click.
const EDGES: i16 = 4;

struct Key {
    pin: Input<'static>,
    pressed: Level,
    down: bool,
    steady: u8,
}

impl Key {
    /// True once per press.
    fn poll(&mut self) -> bool {
        let raw = self.pin.get_level() == self.pressed;
        if raw == self.down {
            self.steady = 0;
            return false;
        }
        self.steady += 1;
        if self.steady < DEBOUNCE_MS {
            return false;
        }
        self.steady = 0;
        self.down = raw;
        raw
    }
}

pub struct Panel {
    keys: [(Key, Button); 3],
    qei: Qei<'static, TIM2>,
    seen: i16,
    piezo: SimplePwm<'static, TIM4>,
    left_ms: u16,
    led: Output<'static>,
}

impl Panel {
    pub fn new(p: board::Panel) -> Panel {
        let key = |pin, pressed| Key { pin, pressed, down: false, steady: 0 };
        let pull = Pull::Up;
        let qei = Qei::new(p.encoder, p.encoder_a, p.encoder_b, qei::Config { ch1_pull: pull, ch2_pull: pull, ..Default::default() });
        let pin = PwmPin::new(p.piezo, OutputType::PushPull);
        Panel {
            keys: [
                (key(Input::new(p.back, Pull::Up), Level::Low), Button::Back),
                (key(Input::new(p.menu, Pull::Down), Level::High), Button::Menu),
                (key(Input::new(p.ok, Pull::Up), Level::Low), Button::Ok),
            ],
            qei,
            seen: 0,
            piezo: SimplePwm::new(p.piezo_tim, None, None, None, Some(pin), hz(4_000), CountingMode::EdgeAlignedUp),
            left_ms: 0,
            led: Output::new(p.led, Level::Low, Speed::Low),
        }
    }

    pub fn button(&mut self) -> Option<Button> {
        // Poll all three, so that none misses its debounce step.
        let mut hit = None;
        for (key, button) in &mut self.keys {
            if key.poll() {
                hit = hit.or(Some(*button));
            }
        }
        hit
    }

    pub fn clicks(&mut self) -> i8 {
        let moved = (self.qei.count() as i16).wrapping_sub(self.seen);
        let clicks = moved / EDGES;
        self.seen = self.seen.wrapping_add(clicks * EDGES);
        clicks.clamp(-8, 8) as i8
    }

    /// Once per millisecond. A tone is never interrupted by a click.
    pub fn sound(&mut self, new: Option<Sound>, output_on: bool) {
        self.led.set_level(if output_on { Level::High } else { Level::Low });
        self.left_ms = self.left_ms.saturating_sub(1);
        let busy = self.left_ms > 0;
        let (freq, ms, percent) = match new {
            Some(Sound::Click { volume }) if !busy => (4_000, 1, 5 + volume as u32 * 45 / 100),
            Some(Sound::Key) => (3_000, 15, 30),
            Some(Sound::Settled) => (2_600, 400, 50),
            Some(Sound::End) => (1_800, 500, 50),
            Some(Sound::Alarm) => (3_600, 900, 50),
            _ => {
                if !busy {
                    self.piezo.channel(Channel::Ch4).disable();
                }
                return;
            }
        };
        self.piezo.set_frequency(hz(freq));
        let mut ch = self.piezo.channel(Channel::Ch4);
        ch.set_duty_cycle_percent(percent.min(50) as u8);
        ch.enable();
        // One more, because the countdown runs before the check.
        self.left_ms = ms + 1;
    }
}
