//! The demo device: the real engine and the real screen code, with a virtual
//! skin in place of the output stage. It speaks the same text protocol as the
//! hardware, so the app cannot tell the two apart.
use bioreso_core::{
    limits,
    protocol::{Command, Line},
    screen::Page,
    sim::Skin,
    Button, Engine, Sense, Settings, Sound, State, Status,
};

const STEP_US: u64 = 1_000;
const REPORT_US: u64 = 500_000;

pub struct Demo {
    engine: Engine,
    pub skin: Skin,
    pub usb: bool,
    /// Pretend that one half of the output bridge has failed.
    pub broken: bool,
    now: u64,
    reported: u64,
    /// Lines "sent" by the device, with the device's own time in seconds.
    pub sent: Vec<(f64, Line)>,
    pub sounds: Vec<(u64, Sound)>,
}

impl Demo {
    /// A device already in the middle of a session, so there is something to see.
    pub fn in_session() -> Demo {
        let mut d = Demo {
            engine: Engine::new(Settings::default()),
            skin: Skin::default(),
            usb: false,
            broken: false,
            now: 0,
            reported: 0,
            sent: vec![],
            sounds: vec![],
        };
        for _ in 0..3 {
            d.press(Button::Ok);
        }
        d.advance(2_000_000);
        for _ in 0..12 {
            d.turn(1);
            d.advance(700_000);
        }
        d.advance(50_000_000);
        d.sounds.clear();
        d
    }

    pub fn press(&mut self, b: Button) {
        self.engine.button(b, self.now);
        self.report();
    }

    pub fn turn(&mut self, clicks: i8) {
        self.engine.rotate(clicks, self.now);
        self.report();
    }

    pub fn receive(&mut self, line: &str) {
        let result = Command::parse(line).and_then(|c| self.engine.command(c, self.now).map(|()| c));
        match result {
            Ok(Command::Ping) => {}
            Ok(_) => self.report(),
            Err(e) => {
                let mut l = Line::new();
                let _ = l.push_str("ERROR:").and_then(|()| l.push_str(e.code()));
                self.sent.push((self.seconds(), l));
            }
        }
    }

    pub fn advance(&mut self, us: u64) {
        let end = self.now + us;
        while self.now < end {
            self.now += STEP_US;
            self.engine.tick(Sense { usb: self.usb, ..Sense::GOOD }, self.now);
            let mut ua = 0;
            if let Some(p) = self.engine.next_pulse(self.now) {
                let mut s = self.skin.pulse(p);
                if self.broken {
                    s.i_minus_ua /= 2;
                }
                self.engine.measured(p, Some(s), self.now);
                ua = if p.is_probe() { 0 } else { p.ua() };
            }
            self.skin.advance(STEP_US as f32 / 1e6, ua.max(self.status().amp_ua));
            if let Some(s) = self.engine.take_sound() {
                self.sounds.push((self.now, s));
            }
            if self.now >= self.reported + REPORT_US {
                self.report();
            }
        }
    }

    fn report(&mut self) {
        self.reported = self.now;
        self.sent.push((self.seconds(), self.status().encode()));
    }

    pub fn seconds(&self) -> f64 { self.now as f64 / 1e6 }
    pub fn now(&self) -> u64 { self.now }
    pub fn page(&self) -> Page { self.engine.page() }
    pub fn status(&self) -> Status { self.engine.status(self.now) }
}

const _: () = assert!(limits::MAX_UA == 30_000 && State::ALL.len() == 5);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_in_a_running_session() {
        let d = Demo::in_session();
        let s = d.status();
        assert_eq!((s.state, s.amp_ua), (State::Running, 6_000));
        assert!(d.sent.len() > 50);
        assert!(d.sent.iter().all(|(_, l)| Status::parse(l).is_some()));
    }

    #[test]
    fn faults_reach_the_phone() {
        let mut d = Demo::in_session();
        d.broken = true;
        d.sent.clear();
        d.advance(1_000_000);
        let last = Status::parse(&d.sent.last().unwrap().1).unwrap();
        assert_eq!(last.state, State::Fault);
    }
}
