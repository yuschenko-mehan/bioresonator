//! Buttons, encoder, piezo and LED, polled once per millisecond.
use crate::board;
use bioreso_core::{sound::Note, Button, Sound};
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
    /// The note being played, and the ones after it.
    left_ms: u16,
    rest: &'static [Note],
    rank: u8,
    percent: u8,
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
            rest: &[],
            rank: 0,
            percent: 0,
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

    /// Once per millisecond. A sound never cuts off a more important one.
    pub fn sound(&mut self, new: Option<Sound>, output_on: bool) {
        self.led.set_level(if output_on { Level::High } else { Level::Low });
        let playing = self.left_ms > 0 || !self.rest.is_empty();
        if let Some(s) = new.filter(|s| !playing || s.rank() >= self.rank && s.rank() > 0) {
            self.rank = s.rank();
            self.rest = s.notes();
            self.left_ms = 0;
            // Clicks follow the current; tones are always equally loud.
            self.percent = match s {
                Sound::Click { volume } => 5 + volume.min(100) * 45 / 100,
                Sound::Key => 30,
                _ => 50,
            };
        } else {
            self.left_ms = self.left_ms.saturating_sub(1);
        }
        if self.left_ms > 0 {
            return;
        }
        let mut next = None;
        if let Some((note, rest)) = self.rest.split_first() {
            (self.left_ms, self.rest, next) = (note.ms, rest, (note.hz > 0).then_some(note.hz));
        }
        if let Some(f) = next {
            self.piezo.set_frequency(hz(f as u32));
        }
        let mut ch = self.piezo.channel(Channel::Ch4);
        if next.is_some() {
            ch.set_duty_cycle_percent(self.percent);
            ch.enable();
        } else {
            ch.disable();
        }
    }
}
