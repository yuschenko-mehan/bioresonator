//! The demo device: the real engine and the real screen code, with a virtual
//! skin in place of the output stage. It speaks the same text protocol as the
//! hardware, so the app cannot tell the two apart.
use bioreso_core::{
    limits,
    protocol::{Command, CommandError, Line},
    screen::Page,
    sim::{Muscle, Skin, Stage},
    Board, Button, Engine, Settings, Size, Sound, State, Status,
};

const STEP_US: u64 = 1_000;
const REPORT_US: u64 = 500_000;
const LISTEN_REPORT_US: u64 = 100_000;

pub struct Demo {
    engine: Engine,
    pub skin: Skin,
    pub usb: bool,
    /// The output stage with its faults.
    pub stage: Stage,
    /// What the muscle input would hear.
    pub muscle: Muscle,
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
            engine: Engine::new(Settings { size: Size::Square50, ..Settings::default() }, Board::V04),
            skin: Skin::default(),
            usb: false,
            stage: Stage::on(Board::V04),
            muscle: Muscle::default(),
            now: 0,
            reported: 0,
            sent: vec![],
            sounds: vec![],
        };
        // No real current here, so nothing has to wait for the bench test.
        d.engine.release_strong_range();
        for _ in 0..4 {
            d.press(Button::Ok);
        }
        d.advance(3_000_000);
        for _ in 0..12 {
            d.turn(1);
            d.advance(700_000);
        }
        d.advance(50_000_000);
        d.sounds.clear();
        d
    }

    /// A session at 30 mA whose skin has just dried out: the current has fallen
    /// and is about to come back by itself.
    pub fn dried_out() -> Demo {
        let mut d = Demo::in_session();
        d.skin.moisture = d.skin.moisture.max(0.6);
        for _ in 0..60 {
            d.turn(1);
            d.advance(50_000);
        }
        d.skin.drying = true;
        for _ in 0..120 {
            d.advance(500_000);
            if d.status().goal_ua > d.status().amp_ua {
                break;
            }
        }
        d.skin.drying = false;
        // Up to the first step back, so that the next ones follow in view.
        let low = d.status().amp_ua;
        for _ in 0..120 {
            d.advance(500_000);
            if d.status().amp_ua > low {
                break;
            }
        }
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
            Err(e) => self.refuse(e),
        }
    }

    pub fn switch(&mut self, strong: bool) {
        self.stage.strong = strong;
        // Until the device has seen it.
        self.advance(2 * STEP_US);
        self.report();
    }

    fn refuse(&mut self, e: CommandError) {
        let mut l = Line::new();
        let _ = l.push_str("ERROR:").and_then(|()| l.push_str(e.code()));
        self.sent.push((self.seconds(), l));
    }

    /// A phone that does not know the code asks for more current. Goes through
    /// the same gate as real Bluetooth; returns the device's answer to it.
    pub fn stranger(&mut self) -> Option<Line> {
        self.engine.line("SET_AMP:9.0", 0, self.now).encode()
    }

    pub fn advance(&mut self, us: u64) {
        let end = self.now + us;
        while self.now < end {
            self.now += STEP_US;
            self.stage.advance(STEP_US as f32 / 1e6, self.engine.healthy());
            // Large electrodes matter most where the current is large.
            self.skin.area = if self.stage.strong { (self.engine.settings().size.area_mm2() as f32 / 314.0).max(1.0) } else { 1.0 };
            self.engine.tick(self.stage.sense(self.usb), self.now);
            if self.engine.listening() {
                self.engine.heard(self.muscle.sample());
            }
            let mut ua = 0;
            if let Some(p) = self.engine.next_pulse(self.now) {
                let s = self.stage.pulse(p, &mut self.skin, self.engine.electrodes_on());
                self.engine.measured(p, Some(s), self.now);
                ua = if p.is_probe() { 0 } else { p.ua() };
            }
            self.skin.advance(STEP_US as f32 / 1e6, ua.max(self.status().amp_ua));
            if let Some(s) = self.engine.take_sound() {
                self.sounds.push((self.now, s));
            }
            let gap = if self.engine.listening() { LISTEN_REPORT_US } else { REPORT_US };
            if self.now >= self.reported + gap {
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

const _: () = assert!(limits::MAX_UA == 30_000 && State::ALL.len() == 7);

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
        d.stage.weak = true;
        d.sent.clear();
        d.advance(1_000_000);
        let last = Status::parse(&d.sent.last().unwrap().1).unwrap();
        assert_eq!(last.state, State::Fault);
    }

    #[test]
    fn a_strangers_phone_changes_nothing() {
        let mut d = Demo::in_session();
        let before = d.status();
        assert_eq!(d.stranger().as_deref(), Some("ERROR:LOCKED"));
        assert_eq!(d.status(), before);
    }

    #[test]
    fn the_self_check_finds_what_a_session_would_not() {
        for (name, fault) in [("stuck", Stage { stuck: true, ..Stage::on(Board::V04) }), ("shorted", Stage { shorted: true, ..Stage::on(Board::V04) })] {
            let mut d = Demo::in_session();
            d.receive("STOP");
            d.stage = fault;
            d.receive("START");
            d.press(Button::Ok);
            d.advance(3_000_000);
            assert_eq!(d.status().state, State::Fault, "{name}");
        }
    }

    #[test]
    fn a_dried_out_session_comes_back() {
        let mut d = Demo::dried_out();
        let s = d.status();
        assert!(s.state == State::Running && s.amp_ua < s.goal_ua, "{s:?}");
        d.advance(90_000_000);
        let later = d.status();
        assert!(later.state == State::Running && later.amp_ua == s.goal_ua, "{later:?}");
    }

    #[test]
    fn the_strong_range_reaches_a_large_muscle() {
        let mut d = Demo::in_session();
        for line in ["STOP", "SET_MODE:E3", "START"] {
            d.receive(line);
            if line == "STOP" {
                d.switch(true);
            }
        }
        d.press(Button::Ok);
        d.advance(2_500_000);
        for _ in 0..150 {
            d.receive("PING");
            d.turn(1);
            d.advance(5_000);
        }
        d.advance(2_000_000);
        let s = d.status();
        assert!(s.state == State::Running && s.amp_ua > 45_000, "{s:?}");
    }

    #[test]
    fn an_imaginary_muscle_reaches_the_phone() {
        let mut d = Demo::in_session();
        d.receive("STOP");
        d.receive("LISTEN");
        d.advance(5_000_000);
        d.muscle.effort = 1.0;
        d.advance(4_000_000);
        d.sent.clear();
        d.advance(1_000_000);
        assert!(d.sent.len() >= 9, "smooth enough to follow");
        let last = Status::parse(&d.sent.last().unwrap().1).unwrap();
        assert!(last.muscle.unwrap().percent().unwrap() > 80, "{last:?}");
    }

    #[test]
    fn a_mock_body_reads_as_the_resistor_it_is() {
        let mut d = Demo::in_session();
        for line in ["STOP", "SET_INNER:1", "START"] {
            d.receive(line);
        }
        d.press(Button::Ok);
        d.advance(2_000_000);
        let s = d.status();
        assert_eq!((s.state, s.amp_ua), (State::Running, 0));
        assert!((450..490).contains(&s.z_ohm.unwrap()), "{:?}", s.z_ohm);
    }
}
