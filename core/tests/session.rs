//! Whole sessions on a virtual skin, plus the safety rules one by one.
use bioreso_core::{limits::*, protocol::*, sim::Skin, *};

struct Rig {
    e: Engine,
    skin: Skin,
    sense: Sense,
    now: u64,
    pulses: Vec<(u64, Pulse)>,
    /// Lets a test corrupt what is measured.
    spoil: fn(Pulse, Sample) -> Option<Sample>,
}

impl Rig {
    fn new() -> Rig {
        Rig { e: Engine::new(Settings::default()), skin: Skin::default(), sense: Sense::GOOD, now: 0, pulses: vec![], spoil: |_, s| Some(s) }
    }
    fn ready() -> Rig {
        let mut r = Rig::new();
        r.e.button(Button::Ok, 0); // splash
        r.e.button(Button::Ok, 0); // contraindications
        r
    }
    fn running() -> Rig {
        let mut r = Rig::ready();
        r.e.button(Button::Ok, r.now);
        r.run(1.5);
        assert_eq!(r.e.state(), State::Running);
        r
    }
    fn run(&mut self, seconds: f32) {
        let end = self.now + (seconds * 1e6) as u64;
        while self.now < end {
            self.now += 1_000;
            self.e.tick(self.sense, self.now);
            if let Some(p) = self.e.next_pulse(self.now) {
                self.pulses.push((self.now, p));
                let s = (self.spoil)(p, self.skin.pulse(p));
                self.e.measured(p, s, self.now);
            }
            let ua = self.amp();
            self.skin.advance(0.001, ua);
        }
    }
    fn amp(&self) -> u32 { self.e.status(self.now).amp_ua }
    fn why(&self) -> Why { self.e.status(self.now).why }
    fn cmd(&mut self, line: &str) -> Result<(), CommandError> {
        self.e.command(Command::parse(line)?, self.now)
    }
}

#[test]
fn no_current_before_the_warnings_are_read() {
    let mut r = Rig::new();
    assert_eq!(r.cmd("START"), Err(CommandError::NotReady));
    r.run(1.0);
    assert!(r.pulses.is_empty());
}

#[test]
fn session_starts_at_zero_and_only_the_person_raises_it() {
    let mut r = Rig::running();
    r.run(20.0);
    assert_eq!(r.amp(), 0);
    assert!(r.pulses.iter().all(|(_, p)| p.is_probe() && p.ua() == PROBE_UA));
    for _ in 0..100 {
        r.e.rotate(1);
    }
    assert_eq!(r.amp(), 30_000);
    r.run(1.0);
    assert!(r.pulses.iter().all(|(_, p)| p.ua() <= MAX_UA));
}

#[test]
fn charge_ceiling_holds_for_every_width() {
    for w in MIN_WIDTH_US..=MAX_WIDTH_US {
        let ua = ceiling_ua(w);
        assert!(ua <= MAX_UA && ua as u64 * w as u64 <= MAX_PHASE_NC as u64 * 1_000);
        assert!(ua >= 10_000);
    }
}

#[test]
fn pulse_rate_is_what_was_set() {
    let mut r = Rig::running();
    for _ in 0..10 {
        r.e.rotate(1);
    }
    r.run(1.0);
    r.pulses.clear();
    r.run(10.0);
    let n = r.pulses.len();
    assert!((790..=810).contains(&n), "{n} pulses in 10 s at 80 Hz");
}

#[test]
fn lifting_an_electrode_drops_the_current_and_it_does_not_come_back() {
    let mut r = Rig::running();
    for _ in 0..12 {
        r.e.rotate(1);
    }
    r.run(1.0);
    r.skin.contact = 0.0;
    r.run(0.05);
    assert_eq!((r.e.state(), r.why(), r.amp()), (State::Probing, Why::NoContact, 0));
    r.skin.contact = 0.8;
    r.run(3.0);
    assert_eq!((r.e.state(), r.amp()), (State::Running, 0));
    r.skin.contact = 0.0;
    r.run(16.0);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::NoContact));
}

#[test]
fn abrupt_change_and_touching_electrodes_drop_the_current() {
    let mut r = Rig::running();
    for _ in 0..8 {
        r.e.rotate(1);
    }
    r.run(2.0);
    r.skin.contact = 0.2;
    r.run(0.1);
    assert_eq!((r.why(), r.amp()), (Why::Jump, 0));

    let mut r = Rig::running();
    r.e.rotate(8);
    r.run(1.0);
    r.skin.touching = true;
    r.run(0.1);
    assert_eq!((r.why(), r.amp()), (Why::Touching, 0));
}

#[test]
fn every_button_stops() {
    for b in [Button::Menu, Button::Back, Button::Ok] {
        let mut r = Rig::running();
        r.e.rotate(4);
        r.e.button(b, r.now);
        r.pulses.clear();
        r.run(2.0);
        assert_eq!((r.e.state(), r.why()), (State::Idle, Why::Stopped));
        assert!(r.pulses.is_empty());
    }
}

#[test]
fn faults_latch() {
    let cases: [(fn(Pulse, Sample) -> Option<Sample>, Why); 3] = [
        (|_, s| Some(Sample { i_minus_ua: s.i_minus_ua / 2, ..s }), Why::Imbalance),
        (|_, s| Some(Sample { i_plus_ua: s.i_plus_ua * 2, ..s }), Why::OverCurrent),
        (|_, _| None, Why::NoReading),
    ];
    for (spoil, why) in cases {
        let mut r = Rig::running();
        r.e.rotate(8);
        r.run(0.5);
        r.spoil = spoil;
        r.run(0.2);
        assert_eq!((r.e.state(), r.why(), r.amp()), (State::Fault, why, 0));
        r.spoil = |_, s| Some(s);
        r.pulses.clear();
        r.run(5.0);
        assert_eq!(r.e.state(), State::Fault);
        assert!(r.pulses.is_empty());
        r.e.button(Button::Back, r.now);
        assert_eq!(r.e.state(), State::Idle);
    }
}

#[test]
fn hardware_trip_cannot_be_cleared_by_a_button() {
    let mut r = Rig::running();
    r.sense.trip = true;
    r.run(0.01);
    r.sense.trip = false;
    r.e.button(Button::Back, r.now);
    assert_eq!((r.e.state(), r.why()), (State::Fault, Why::HardwareTrip));
}

#[test]
fn usb_blocks_and_stops() {
    let mut r = Rig::running();
    r.sense.usb = true;
    r.run(0.01);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::Usb));
    r.e.button(Button::Ok, r.now);
    assert_eq!(r.e.state(), State::Idle);
    assert_eq!(r.cmd("START"), Err(CommandError::Blocked));
    r.sense.usb = false;
    r.run(0.01);
    assert_eq!(r.why(), Why::Nothing);
}

#[test]
fn bad_rail_and_empty_battery_stop() {
    let mut r = Rig::running();
    assert!(r.e.healthy());
    r.sense.rail_mv = 15_000;
    r.run(0.01);
    assert_eq!((r.e.state(), r.why()), (State::Fault, Why::Rail));
    assert!(!r.e.healthy(), "a fault must also starve the external cut-off");
    let mut r = Rig::running();
    r.sense.battery_mv = 3_000;
    r.run(0.01);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::BatteryLow));
}

#[test]
fn phone_start_needs_a_press_on_the_device() {
    let mut r = Rig::ready();
    r.cmd("START").unwrap();
    r.run(5.0);
    assert_eq!(r.e.state(), State::Confirm);
    assert!(r.pulses.is_empty());
    r.run(11.0);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::NotConfirmed));
    r.cmd("START").unwrap();
    r.e.button(Button::Ok, r.now);
    assert_eq!(r.e.state(), State::Probing);
}

#[test]
fn phone_raises_in_small_steps_and_must_stay_in_touch() {
    let mut r = Rig::running();
    assert_eq!(r.cmd("SET_AMP:10.0"), Err(CommandError::TooFast));
    r.cmd("SET_AMP:0.5").unwrap();
    assert_eq!(r.cmd("SET_AMP:1.0"), Err(CommandError::TooFast));
    r.run(0.3);
    r.cmd("SET_AMP:1.0").unwrap();
    r.cmd("SET_AMP:0.2").unwrap(); // lowering is always allowed
    r.run(3.1);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::LinkLost));
}

#[test]
fn a_phone_that_only_watches_does_not_end_the_session() {
    let mut r = Rig::running();
    r.cmd("PING").unwrap();
    r.run(10.0);
    assert_eq!(r.e.state(), State::Running);
}

#[test]
fn time_limit_ends_the_session_and_lost_contact_does_not_refill_it() {
    let mut r = Rig::ready();
    r.cmd("SET_TIME:1").unwrap();
    r.e.button(Button::Ok, r.now);
    r.run(41.0);
    r.skin.contact = 0.0;
    r.run(1.0);
    r.skin.contact = 0.8;
    r.run(2.0);
    assert_eq!(r.e.state(), State::Running);
    assert!(r.e.status(r.now).left_s <= 20);
    r.run(21.0);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::TimeUp));
}

#[test]
fn settling_is_noticed_once() {
    let mut r = Rig::running();
    r.e.rotate(10);
    let mut heard = 0;
    for _ in 0..500 {
        r.run(1.0);
        heard += (r.e.take_sound() == Some(Sound::Settled)) as u32;
    }
    assert_eq!(heard, 1);
    assert!(r.e.status(r.now).settled);
}

#[test]
fn bursts_rest_between_contractions() {
    let mut r = Rig::ready();
    r.cmd("SET_MODE:M2").unwrap();
    r.e.button(Button::Ok, r.now);
    r.run(1.0);
    r.e.rotate(10);
    r.run(24.0);
    assert_eq!((r.e.state(), r.amp()), (State::Running, 5_000));
    assert!(r.pulses.iter().any(|(_, p)| p.ua() == 5_000));
    let longest_rest = {
        let mut last = r.pulses[0].0;
        let mut best = 0;
        for (t, p) in &r.pulses {
            if !p.is_probe() {
                best = best.max(t - last);
                last = *t;
            }
        }
        best
    };
    assert!(longest_rest > 8_000_000);
}

#[test]
fn commands_round_trip_and_junk_is_refused() {
    let all = [
        Command::Ping, Command::GetStatus, Command::Start, Command::Stop, Command::SetAmp(5_500), Command::SetMode(Mode::M3),
        Command::SetWidth(150), Command::SetFreq(77), Command::SetTime(20), Command::SetSound(false), Command::SetLang(Lang::En),
        Command::SaveProfile(3), Command::LoadProfile(1),
    ];
    for c in all {
        assert_eq!(Command::parse(&c.encode()), Ok(c));
        assert!(c.encode().len() < 20, "fits one Bluetooth packet");
    }
    for junk in ["", "START:1", "SET_AMP", "SET_AMP:", "SET_AMP:-1", "SET_AMP:30.1", "SET_AMP:300", "SET_AMP:1e1", "SET_AMP:5.55", "SET_AMP:+5",
        "SET_WIDTH:49", "SET_WIDTH:301", "SET_FREQ:9", "SET_FREQ:151", "SET_TIME:0", "SET_TIME:21", "SET_MODE:M4", "SAVE_PROFILE:0", "LOAD_PROFILE:4", "start"] {
        assert_eq!(Command::parse(junk), Err(CommandError::Bad), "{junk}");
    }
    assert_eq!(Command::parse("SET_WAVE:sine_50Hz"), Err(CommandError::Unsupported));
}

#[test]
fn status_round_trips_and_half_a_status_is_refused() {
    let mut r = Rig::running();
    r.e.rotate(11);
    r.run(1.0);
    for w in Why::ALL {
        let s = Status { why: *w, ..r.e.status(r.now) };
        let line = s.encode();
        assert_eq!(Status::parse(&line), Some(s));
        assert!(line.len() < 158, "{} bytes", line.len());
        assert_eq!(Status::parse(&line[..line.len() / 2]), None);
    }
}

#[test]
fn line_reader_survives_pieces_and_floods() {
    let mut l = LineReader::new();
    let mut feed = |s: &str| s.bytes().filter_map(|b| l.push(b)).map(|l| l.to_string()).collect::<Vec<_>>();
    assert!(feed("SET_A").is_empty());
    assert_eq!(feed("MP:5\r\n\nSTOP\n"), ["SET_AMP:5", "STOP"]);
    assert!(feed(&"x".repeat(500)).is_empty());
    assert_eq!(feed("START\nSTOP\n"), ["STOP"], "the flooded line is dropped whole");
}

#[test]
fn settings_round_trip_and_damage_is_noticed() {
    let mut s = Settings { lang: Lang::En, sound: false, last_ua: 7_500, ..Settings::default() };
    s.slots[2].hz = 33;
    let b = s.pack();
    assert_eq!(Settings::unpack(&b), Some(s));
    for i in 0..b.len() {
        let mut bad = b;
        bad[i] ^= 0x10;
        assert_eq!(Settings::unpack(&bad), None);
    }
    assert_eq!(Settings::unpack(&[0xFF; 32]), None);
}

#[test]
fn dac_never_exceeds_the_request() {
    for ua in (0..=40_000).step_by(100) {
        let code = analog::dac_code(ua) as f64;
        let out = code * 3.3 / 4095.0 * 10.0 / 50.2 / 22.0 * 1e6;
        assert!(out <= ua.min(30_000) as f64 + 0.01 && out >= ua.min(29_800) as f64 - 10.0, "{ua}: {out}");
    }
    assert!(analog::sense_ua(819) > 29_900 && analog::sense_ua(819) < 30_100);
}

#[test]
fn setting_never_waits_above_the_current_that_flows() {
    let mut r = Rig::running();
    r.skin = Skin::with(0.3, 0.1); // dry and loose: 24 V cannot push 30 mA here
    r.e.rotate(10);
    r.run(3.0);
    let mut last = r.amp();
    for _ in 0..40 {
        r.e.rotate(1);
        r.run(0.5);
        last = r.amp();
    }
    assert_eq!(r.e.state(), State::Running);
    assert!(last < 20_000, "setting {last} is far above what can flow");
    let set = last;
    r.skin.contact = 0.5; // contact improves a little, nobody touches the knob
    r.run(1.0);
    assert!(r.amp() <= set, "the current must not rise by itself");
}
