//! Whole sessions on a virtual skin, plus the safety rules one by one.
use bioreso_core::{limits::*, pairing::{Key, Signer}, protocol::*, screen::Page, sim::{Skin, Stage}, *};

struct Rig {
    e: Engine,
    skin: Skin,
    stage: Stage,
    sense: Sense,
    now: u64,
    pulses: Vec<(u64, Pulse)>,
    /// Lets a test corrupt what is measured.
    spoil: fn(Pulse, Sample) -> Option<Sample>,
}

impl Rig {
    /// Moves everything into a device with this board, keeping its settings.
    fn board(&mut self, board: Board) {
        let was_ready = self.e.page() != Page::Splash;
        (self.e, self.stage, self.sense.rail_mv) = (Engine::new(*self.e.settings(), board), Stage::on(board), 70_000);
        if was_ready {
            (0..3).for_each(|_| self.e.button(Button::Ok, self.now));
        }
    }
    fn new() -> Rig {
        Rig { e: Engine::new(Settings::default(), Board::V03), skin: Skin::default(), stage: Stage::default(), sense: Sense::GOOD, now: 0, pulses: vec![], spoil: |_, s| Some(s) }
    }
    fn ready() -> Rig {
        let mut r = Rig::new();
        r.e.button(Button::Ok, 0); // splash
        r.e.button(Button::Ok, 0); // contraindications
        r.e.rotate(4, 0);
        r.e.button(Button::Ok, 0); // electrodes, 5 × 5 cm
        r
    }
    fn running() -> Rig {
        let mut r = Rig::ready();
        r.e.button(Button::Ok, r.now);
        r.run(2.0);
        assert_eq!(r.e.state(), State::Running);
        r.pulses.clear();
        r
    }
    fn run(&mut self, seconds: f32) {
        let end = self.now + (seconds * 1e6) as u64;
        while self.now < end {
            self.now += 1_000;
            self.stage.advance(0.001, self.e.healthy());
            // A test that sets the rail itself wants exactly that.
            let rail_mv = self.sense.rail_mv.min(self.stage.rail_mv as u32);
            self.e.tick(Sense { rail_mv, ..self.sense }, self.now);
            if let Some(p) = self.e.next_pulse(self.now) {
                self.pulses.push((self.now, p));
                let s = (self.spoil)(p, self.stage.pulse(p, &mut self.skin, self.e.electrodes_on()));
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
        r.e.rotate(1, r.now);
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
        r.e.rotate(1, r.now);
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
        r.e.rotate(1, r.now);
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
        r.e.rotate(1, r.now);
    }
    r.run(2.0);
    r.skin.contact = 0.2;
    r.run(0.1);
    assert_eq!((r.why(), r.amp()), (Why::Jump, 0));

    let mut r = Rig::running();
    r.e.rotate(8, r.now);
    r.run(1.0);
    r.skin.touching = true;
    r.run(0.1);
    assert_eq!((r.why(), r.amp()), (Why::Touching, 0));
}

#[test]
fn every_button_stops() {
    for b in [Button::Menu, Button::Back, Button::Ok] {
        let mut r = Rig::running();
        r.e.rotate(4, r.now);
        r.e.button(b, r.now);
        r.pulses.clear();
        r.run(2.0);
        assert_eq!((r.e.state(), r.why()), (State::Idle, Why::Stopped));
        assert!(r.pulses.is_empty());
    }
}

#[test]
fn faults_latch() {
    type Fault = fn(Pulse, Sample) -> Option<Sample>;
    let cases: [(Fault, Why); 3] = [
        (|_, s| Some(Sample { i_minus_ua: s.i_minus_ua / 2, ..s }), Why::Imbalance),
        (|_, s| Some(Sample { i_plus_ua: s.i_plus_ua * 2, ..s }), Why::OverCurrent),
        (|_, _| None, Why::NoReading),
    ];
    for (spoil, why) in cases {
        let mut r = Rig::running();
        r.e.rotate(8, r.now);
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
    assert_eq!(r.e.state(), State::Checking);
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
    r.e.rotate(10, r.now);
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
    r.e.rotate(10, r.now);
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
        Command::SetWidth(150), Command::SetFreq(77), Command::SetTime(20), Command::SetSound(Volume::NoClicks), Command::SetSound(Volume::AlarmsOnly), Command::SetLang(Lang::En),
        Command::SaveProfile(3), Command::LoadProfile(1),
    ];
    for c in all {
        assert_eq!(Command::parse(&c.encode()), Ok(c));
        assert!(c.encode().len() < 20, "fits one Bluetooth packet");
    }
    for junk in ["", "START:1", "SET_AMP", "SET_AMP:", "SET_AMP:-1", "SET_AMP:100.1", "SET_AMP:300", "SET_AMP:1e1", "SET_AMP:5.55", "SET_AMP:+5",
        "SET_WIDTH:49", "SET_WIDTH:301", "SET_FREQ:9", "SET_FREQ:151", "SET_TIME:0", "SET_TIME:21", "SET_MODE:M4", "SET_MODE:E6", "SET_SOUND:3", "SET_SOUND:", "SAVE_PROFILE:0", "LOAD_PROFILE:4", "start"] {
        assert_eq!(Command::parse(junk), Err(CommandError::Bad), "{junk}");
    }
    assert_eq!(Command::parse("SET_WAVE:sine_50Hz"), Err(CommandError::Unsupported));
}

#[test]
fn status_round_trips_and_half_a_status_is_refused() {
    let mut r = Rig::running();
    r.e.rotate(11, r.now);
    r.run(1.0);
    for w in Why::ALL {
        let s = Status { why: *w, ..r.e.status(r.now) };
        let line = s.encode();
        assert_eq!(Status::parse(&line), Some(s));
        assert!(line.len() < 185, "{} bytes", line.len());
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
fn settings_from_before_the_new_modes_still_load() {
    // Written by 0.1.0: modes were numbered S1, M1, M2, M3, and sound was one bit.
    for (number, mode) in [(0, Mode::S1), (1, Mode::M1), (2, Mode::M2), (3, Mode::M3)] {
        assert_eq!((mode as u8, Mode::stored(number)), (number, Some(mode)));
    }
    let mut b = Settings::default().pack();
    assert_eq!(b[1], 0b10, "sound on, Ukrainian, as before");
    for m in Mode::ALL {
        let s = Settings { now: settings::Profile::preset(m), ..Settings::default() };
        b = s.pack();
        assert_eq!(Settings::unpack(&b), Some(s), "{m:?}");
    }
    assert_eq!(Mode::stored(10), None);
}

#[test]
fn settings_round_trip_and_damage_is_noticed() {
    let mut s = Settings { lang: Lang::En, sound: Volume::NoClicks, last_ua: 7_500, ..Settings::default() };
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
        let code = Board::V03.scale(false).dac_code(ua) as f64;
        let out = code * 3.3 / 4095.0 * 10.0 / 50.2 / 22.0 * 1e6;
        assert!(out <= ua.min(30_000) as f64 + 0.01 && out >= ua.min(29_800) as f64 - 10.0, "{ua}: {out}");
    }
    assert!(Board::V03.scale(false).sense_ua(819) > 29_900 && Board::V03.scale(false).sense_ua(819) < 30_100);
}

#[test]
fn setting_never_waits_above_the_current_that_flows() {
    let mut r = Rig::running();
    r.skin = Skin::with(0.3, 0.1); // dry and loose: 24 V cannot push 30 mA here
    r.e.rotate(10, r.now);
    r.run(3.0);
    let mut last = r.amp();
    for _ in 0..40 {
        r.e.rotate(1, r.now);
        r.run(0.5);
        last = r.amp();
    }
    assert_eq!(r.e.state(), State::Running);
    assert!(last < 20_000, "setting {last} is far above what can flow");
    // Contact improves a little, nobody touches the knob: no leap to the setting
    // that was asked for in vain, only slow steps to what has really flowed.
    let felt = r.e.status(r.now).goal_ua;
    r.skin.contact = 0.5;
    r.run(1.0);
    assert!(r.amp() <= last + STEP_UA, "the current must not leap");
    r.run(60.0);
    assert!(r.amp() <= felt, "never more than the person has felt");
}

/// 8 mA on moist skin, which then dries until 24 V cannot push that much.
fn dried_out() -> Rig {
    let mut r = Rig::running();
    r.skin = Skin::with(0.5, 1.0);
    r.run(3.0);
    r.e.rotate(16, r.now);
    r.run(2.0);
    assert_eq!((r.amp(), r.e.status(r.now).goal_ua), (8_000, 8_000));
    r.skin.drying = true;
    r.run(60.0);
    assert_eq!(r.e.state(), State::Running);
    assert!(r.amp() < 7_000, "{}", r.amp());
    r
}

#[test]
fn current_follows_the_skin_down_and_slowly_back() {
    let mut r = dried_out();
    assert_eq!(r.e.status(r.now).goal_ua, 8_000);
    r.skin.drying = false;
    let mut last = r.amp();
    let mut raised_at = 0;
    for _ in 0..180_000 {
        r.run(0.001);
        r.skin.moisture = (r.skin.moisture + 0.000_02).min(1.0);
        if r.amp() > last {
            assert!(r.amp() - last <= STEP_UA && r.now >= raised_at + RETURN_STEP_US, "too fast");
            raised_at = r.now;
        }
        last = r.amp();
        assert!(last <= 8_000);
    }
    assert_eq!((r.e.state(), last), (State::Running, 8_000));
}

#[test]
fn a_person_who_turns_down_stays_down() {
    let mut r = dried_out();
    r.e.rotate(-1, r.now);
    let chosen = r.amp();
    r.skin.drying = false;
    r.run(120.0);
    assert!(r.amp() <= chosen);
}

#[test]
fn a_jump_in_contact_forgets_the_level() {
    let mut r = dried_out();
    r.skin.contact = 0.0;
    r.run(1.0);
    r.skin = Skin::with(0.8, 0.7);
    r.run(60.0);
    assert_eq!((r.e.state(), r.amp(), r.e.status(r.now).goal_ua), (State::Running, 0, 0));
}

/// Runs and collects every sound with its time in milliseconds.
fn listen(r: &mut Rig, seconds: f32) -> Vec<(u64, Sound)> {
    let mut heard = vec![];
    for _ in 0..(seconds * 1e3) as u32 {
        r.run(0.001);
        if let Some(s) = r.e.take_sound() {
            heard.push((r.now / 1_000, s));
        }
    }
    heard
}

fn in_mode(mode: Mode) -> Rig {
    let mut r = Rig::ready();
    r.cmd(&Command::SetMode(mode).encode()).unwrap();
    r.e.button(Button::Ok, r.now);
    r.run(1.5);
    assert_eq!(r.e.state(), State::Running, "{mode:?}");
    r
}

#[test]
fn every_mode_keeps_the_limits_and_finishes_its_session() {
    for m in Mode::ALL {
        let mut r = in_mode(m);
        r.e.rotate(100, r.now);
        r.run(130.0);
        assert_eq!(r.e.state(), State::Running, "{m:?}: {:?}", r.why());
        let s = r.e.status(r.now);
        let real: Vec<_> = r.pulses.iter().filter(|(_, p)| !p.is_probe()).collect();
        assert!(!real.is_empty());
        assert!(real.iter().all(|(_, p)| p.ua() <= ceiling_ua(s.width_us) && p.ua() * p.width_us() as u32 / 1_000 <= MAX_PHASE_NC));
        assert!(r.pulses.windows(2).all(|w| w[1].0 - w[0].0 >= 1_000_000 / MAX_HZ as u64 * 3 / 4), "{m:?}");
        // Contact is checked at least every 0.1 s, whatever the program does.
        // A visit to the inner load adds the travel of the relay, once a minute.
        let late: Vec<_> = r.pulses.windows(2).map(|w| w[1].0 - w[0].0).filter(|gap| *gap > 102_000).collect();
        assert!(late.len() <= 4 && late.iter().all(|gap| *gap <= 123_000), "{m:?} {late:?}");
    }
}

#[test]
fn slow_modes_keep_their_rate_and_watch_the_contact_in_between() {
    let mut r = in_mode(Mode::E1);
    r.e.rotate(10, r.now);
    r.pulses.clear();
    r.run(20.0);
    let real = r.pulses.iter().filter(|(_, p)| !p.is_probe()).count();
    assert!((19..=21).contains(&real), "{real} twitches in 20 s");
    r.skin.contact = 0.0;
    r.run(0.12);
    assert_eq!((r.e.state(), r.why(), r.amp()), (State::Probing, Why::NoContact, 0));

    // An abrupt change is noticed by the test pulses too.
    let mut r = in_mode(Mode::E1);
    r.e.rotate(10, r.now);
    r.run(2.35);
    r.skin.contact = 0.2;
    r.run(0.12);
    assert_eq!((r.why(), r.amp()), (Why::Jump, 0));
}

#[test]
fn dense_and_disperse_take_turns() {
    let mut r = in_mode(Mode::P1);
    r.e.rotate(10, r.now);
    let from = r.now;
    r.pulses.clear();
    r.run(6.0);
    let count = |a: u64, b: u64| r.pulses.iter().filter(|(t, p)| !p.is_probe() && (a..b).contains(&((t - from) / 1_000))).count();
    assert!((5..=7).contains(&count(0, 3_000)), "{}", count(0, 3_000));
    assert!((290..=305).contains(&count(3_000, 6_000)), "{}", count(3_000, 6_000));
}

#[test]
fn a_resting_muscle_cannot_be_given_more_current() {
    let mut r = in_mode(Mode::E3);
    r.run(15.0); // into the rest, but with no current set there is no rest
    assert!(!r.e.status(r.now).rest);
    r.e.rotate(10, r.now); // starts a contraction right away
    r.run(5.0);
    assert!(r.pulses.last().unwrap().1.ua() == 5_000);
    r.run(4.0); // fading
    r.e.rotate(4, r.now);
    assert_eq!(r.amp(), 5_000);
    r.run(3.0); // resting
    assert!(r.e.status(r.now).rest);
    r.e.rotate(4, r.now);
    assert_eq!(r.cmd("SET_AMP:5.5"), Err(CommandError::Resting));
    r.cmd("SET_AMP:4.0").unwrap(); // less is always allowed
    r.run(0.5);
    assert_eq!(r.amp(), 4_000);
    r.cmd("STOP").unwrap();
    assert_eq!(r.e.state(), State::Idle);
}

#[test]
fn a_cue_comes_before_each_contraction_and_a_rest_after_it() {
    let mut r = in_mode(Mode::E5);
    assert!(!listen(&mut r, 20.0).iter().any(|(_, s)| matches!(s, Sound::Cue | Sound::Rest)), "no current, nothing to announce");
    r.e.rotate(8, r.now);
    let from = r.now / 1_000;
    let heard: Vec<_> = listen(&mut r, 40.0).into_iter().filter(|(_, s)| s.rank() == 2).map(|(t, s)| ((t - from).div_ceil(100), s)).collect();
    assert_eq!(heard, [(60, Sound::Rest), (170, Sound::Cue), (240, Sound::Rest), (350, Sound::Cue)]);

    let mut r = in_mode(Mode::E2);
    r.e.rotate(8, r.now);
    assert!(!listen(&mut r, 20.0).iter().any(|(_, s)| matches!(s, Sound::Cue | Sound::Rest)), "2 s of rest are too short to announce");
}

#[test]
fn sounds_tell_the_course_of_a_session() {
    let mut r = Rig::ready();
    r.cmd("SET_TIME:2").unwrap();
    r.e.button(Button::Ok, r.now);
    let heard: Vec<_> = listen(&mut r, 122.0).into_iter().map(|(_, s)| s).collect();
    assert_eq!(heard, [Sound::Key, Sound::Ready, Sound::LastMinute, Sound::End]);

    let mut r = Rig::running();
    r.e.take_sound();
    r.skin.contact = 0.0;
    r.sense.battery_mv = BATT_LOW_MV - 50;
    let heard: Vec<_> = listen(&mut r, 5.0).into_iter().map(|(_, s)| s).collect();
    assert_eq!(heard, [Sound::BatteryLow, Sound::ContactLost]);
}

#[test]
fn alarms_sound_even_when_everything_else_is_silent() {
    for (volume, clicks, signals) in [(1, true, true), (2, false, true), (0, false, false)] {
        let mut r = Rig::ready();
        r.cmd(&format!("SET_SOUND:{volume}")).unwrap();
        r.e.button(Button::Ok, r.now);
        let heard = listen(&mut r, 1.5);
        assert_eq!(heard.iter().any(|(_, s)| *s == Sound::Ready), signals);
        r.e.rotate(8, r.now);
        assert_eq!(listen(&mut r, 1.0).iter().any(|(_, s)| matches!(s, Sound::Click { .. })), clicks);
        r.skin.contact = 0.0;
        assert!(listen(&mut r, 1.0).iter().any(|(_, s)| *s == Sound::ContactLost));
        r.sense.trip = true;
        assert_eq!(listen(&mut r, 0.1).last().map(|(_, s)| *s), Some(Sound::Alarm));
    }
}

#[test]
fn the_longest_status_fits_one_line() {
    let s = Status {
        size: Size::Round10, care: Some(10), inner: true, hidden: true, can_listen: true, strong: true, muscle: None,
        state: State::Confirm, why: Why::NotConfirmed, mode: Mode::E1, amp_ua: 30_000, goal_ua: 30_000, max_ua: 30_000, width_us: 300, hz: 150,
        z_ohm: Some(9_999_999), rs_ohm: Some(9_999_999), battery: 100, left_s: 1_200, minutes: 20, settled: true,
        sound: Volume::NoClicks, lang: Lang::Uk, rest: true,
    };
    assert_eq!(Status::parse(&s.encode()), Some(s), "{} bytes", s.encode().len());
}

#[test]
fn a_stranger_can_only_stop() {
    let mut r = Rig::running();
    r.e.rotate(4, r.now);
    let locked = Reply::Refused(CommandError::Locked);
    for line in ["SET_AMP:2.5", "START", "PING", "GET_STATUS", "SET_AMP:2.5#1#00000000", "SET_MODE:E3"] {
        assert_eq!(r.e.line(line, 1, r.now), locked);
    }
    assert_eq!(r.amp(), 2_000);
    assert_eq!(r.e.line("HELLO:1", 1, r.now), Reply::Refused(CommandError::Busy), "no code over a running session");
    r.e.line("STOP", 1, r.now);
    assert_eq!(r.e.state(), State::Idle);
}

#[test]
fn the_code_on_the_screen_opens_the_device() {
    let mut r = Rig::ready();
    let Reply::Salt(salt) = r.e.line("HELLO:000000ff", 42 << 32 | 9, r.now) else { panic!() };
    assert_eq!(r.e.page(), Page::Code(42));
    let mut phone = Signer::new(Key::new(42, 0xff, salt));
    assert_eq!(r.e.line(&phone.sign("PING"), 1, r.now), Reply::Quiet);
    assert_eq!(r.e.page(), Page::Main);
    assert_eq!(r.e.line(&phone.sign("START"), 1, r.now), Reply::Done);
    r.e.button(Button::Ok, r.now);
    // Signed or not, a phone still has to stay in touch.
    r.run(4.0);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::LinkLost));

    // Any button puts a code away and does nothing else.
    r.e.line("HELLO:1", 7 << 32, r.now);
    r.e.button(Button::Ok, r.now);
    assert_eq!((r.e.page(), r.e.state()), (Page::Main, State::Idle));
}

#[test]
fn small_electrodes_get_less_current() {
    for size in Size::ALL {
        for w in (MIN_WIDTH_US..=MAX_WIDTH_US).step_by(10) {
            for hz in MIN_HZ..=MAX_HZ {
                let ua = size.ceiling_ua(w, hz, board::SENSORY) as f64;
                let rms = ua * (2.0 * w as f64 * 1e-6 * hz as f64).sqrt();
                assert!(ua >= STEP_UA as f64 && ua <= ceiling_ua(w) as f64);
                assert!(rms <= 2_000.0 * size.area_mm2() as f64 / 100.0, "{size:?} {w} {hz}");
            }
        }
    }
    let mut r = Rig::ready();
    r.cmd("SET_SIZE:0").unwrap();
    assert_eq!(r.e.status(0).max_ua, 12_000);
    r.e.button(Button::Ok, r.now);
    r.run(2.0);
    r.e.rotate(100, r.now);
    assert_eq!(r.amp(), 12_000);
    assert_eq!(r.cmd("SET_SIZE:4"), Err(CommandError::Busy));
    // The fastest moment of a program counts, not its slow start.
    let p1 = Settings { size: Size::Round10, now: settings::Profile::preset(Mode::P1), ..Settings::default() };
    assert_eq!(p1.ceiling_ua(board::SENSORY), 7_500);
}

#[test]
fn the_self_check_runs_before_the_electrodes_are_connected() {
    let mut r = Rig::ready();
    r.e.button(Button::Ok, r.now);
    while r.e.state() == State::Checking {
        assert!(!r.e.electrodes_on());
        r.run(0.001);
    }
    let ua: Vec<_> = r.pulses.iter().map(|(_, p)| p.ua()).collect();
    assert_eq!(ua, [PROBE_UA, CHECK_UA, CHECK_UA, CHECK_UA, CHECK_UA]);
    let connected = r.now;
    r.run(0.1);
    assert!(r.pulses[5].0 >= connected + RELAY_US - 1_000);
}

#[test]
fn a_failed_self_check_never_reaches_the_electrodes() {
    let broken = [
        Stage { stuck: true, ..Stage::default() },
        Stage { weak: true, ..Stage::default() },
        Stage { shorted: true, ..Stage::default() },
    ];
    for stage in broken {
        let mut r = Rig::ready();
        r.stage = stage;
        r.e.button(Button::Ok, r.now);
        for _ in 0..5_000 {
            r.run(0.001);
            assert!(!r.e.electrodes_on(), "{stage:?} at {}", r.now);
        }
        assert_eq!((r.e.state(), r.why()), (State::Fault, Why::SelfCheck), "{stage:?}");
        // Without the relay the first weak pulse meets skin, not 1 kΩ.
        assert!(r.pulses.iter().all(|(_, p)| !stage.shorted || p.ua() == PROBE_UA));
    }
}

#[test]
fn a_switch_that_fails_during_a_session_is_noticed() {
    let mut r = Rig::running();
    r.e.rotate(4, r.now);
    r.run(0.5);
    r.stage.shorted = true;
    r.run(0.1);
    assert_eq!((r.e.state(), r.why()), (State::Fault, Why::Switch));
}

#[test]
fn healthy_skin_never_looks_like_a_broken_switch() {
    for contact in [0.1, 0.3, 0.8, 1.0] {
        for moisture in [0.0, 0.3, 0.7, 1.0] {
            for width_us in [50, 100, 300] {
                let mut r = Rig::ready();
                r.skin = Skin::with(contact, moisture);
                r.cmd(&format!("SET_WIDTH:{width_us}")).unwrap();
                r.e.button(Button::Ok, r.now);
                r.run(3.0);
                r.e.rotate(10, r.now);
                r.run(3.0);
                assert_ne!(r.e.state(), State::Fault, "{contact} {moisture} {width_us}: {:?}", r.why());
            }
        }
    }
}

#[test]
fn a_mock_body_gets_everything_and_the_electrodes_nothing() {
    for mode in Mode::ALL {
        let mut r = Rig::ready();
        r.skin.contact = 0.0; // nobody is there
        r.cmd(&format!("SET_MODE:{}", mode.code())).unwrap();
        r.cmd("SET_INNER:1").unwrap();
        r.e.button(Button::Ok, r.now);
        for i in 0..200 {
            r.run(0.1);
            assert!(!r.e.electrodes_on());
            if i == 30 {
                r.e.rotate(6, r.now);
            }
        }
        let s = r.e.status(r.now);
        assert_eq!((s.state, s.z_ohm.map(|z| z.div_ceil(100))), (State::Running, Some(10)), "{mode:?}");
        assert!(r.pulses.iter().any(|(_, p)| p.ua() == 3_000), "{mode:?}");
    }
}

#[test]
fn the_output_is_rechecked_during_a_session() {
    for (mode, within) in [(Mode::S1, 61.0), (Mode::M2, 73.0)] {
        let mut r = Rig::ready();
        r.cmd(&format!("SET_MODE:{}", mode.code())).unwrap();
        r.e.button(Button::Ok, r.now);
        r.run(2.0);
        r.e.rotate(4, r.now);
        r.pulses.clear();
        let (mut away, mut visits) = (0, 0);
        for _ in 0..(within * 1_000.0) as u32 {
            r.run(0.001);
            visits += (away == 0 && !r.e.electrodes_on()) as u32;
            away = if r.e.electrodes_on() { 0 } else { away + 1 };
            assert!(away <= 25, "{away} ms on the inner load");
        }
        assert_eq!(visits, 1, "{mode:?}");
        assert_eq!(r.pulses.iter().filter(|(_, p)| p.ua() == CHECK_UA).count(), 1);
        assert_eq!((r.e.state(), r.amp()), (State::Running, 2_000), "the session goes on as it was");
        // This short cannot be seen on skin, only on the inner load.
        r.spoil = |p, s| Some(if p.ua() == CHECK_UA { Sample { v_late_mv: 200, ..s } } else { s });
        r.run(100.0);
        assert_eq!((r.e.state(), r.why()), (State::Fault, Why::SelfCheck));
    }
}

#[test]
fn reading_a_muscle_lets_nothing_out() {
    let mut r = Rig::new();
    assert_eq!(r.cmd("LISTEN"), Err(CommandError::Unsupported), "a board without the input");
    r.board(Board::V04);
    assert_eq!(r.cmd("LISTEN"), Ok(()));
    let mut muscle = sim::Muscle::default();
    for (effort, seconds) in [(0.0, 5), (1.0, 4), (0.5, 2)] {
        muscle.effort = effort;
        for _ in 0..seconds * 1_000 {
            r.run(0.001);
            assert!(!r.e.output_on() && !r.e.electrodes_on() && !r.e.healthy());
            r.e.heard(muscle.sample());
        }
    }
    assert!(r.pulses.is_empty());
    let percent = r.e.status(r.now).muscle.unwrap().percent().unwrap();
    assert!((42..=58).contains(&percent), "{percent} % at half effort");
    assert_eq!(r.cmd("SET_MODE:M1"), Err(CommandError::Busy));
    r.e.button(Button::Back, r.now);
    assert_eq!((r.e.state(), r.e.status(r.now).muscle), (State::Idle, None));
    r.cmd("LISTEN").unwrap();
    r.sense.usb = true;
    r.run(0.01);
    assert_eq!((r.e.state(), r.why()), (State::Idle, Why::Usb), "mains may reach the electrodes through USB");
}

#[test]
fn a_session_after_reading_checks_the_output_as_always() {
    let mut r = Rig::ready();
    r.board(Board::V04);
    r.cmd("LISTEN").unwrap();
    r.run(1.0);
    r.e.button(Button::Ok, r.now);
    r.e.button(Button::Ok, r.now);
    assert_eq!(r.e.state(), State::Checking);
    r.run(2.5);
    assert_eq!(r.e.state(), State::Running);
}

#[test]
fn a_hidden_program_shows_itself_before_it_can_be_changed() {
    let mut r = Rig::ready();
    r.cmd("SET_MODE:M1").unwrap();
    r.cmd("SET_HIDDEN:1").unwrap();
    r.e.rotate(1, r.now);
    let s = r.e.status(r.now);
    assert_eq!((s.hidden, s.mode), (false, Mode::M1));
    r.e.rotate(1, r.now);
    assert_ne!(r.e.status(r.now).mode, Mode::M1);
}

#[test]
fn a_hidden_program_is_not_given_away_by_its_sounds() {
    let mut r = Rig::ready();
    r.cmd("SET_MODE:M2").unwrap();
    r.cmd("SET_HIDDEN:1").unwrap();
    r.e.button(Button::Ok, r.now);
    r.run(2.0);
    r.e.rotate(6, r.now);
    r.e.take_sound();
    for _ in 0..14_000 {
        r.run(0.001);
        let s = r.e.take_sound();
        assert!(!matches!(s, Some(Sound::Click { .. } | Sound::Cue | Sound::Rest)), "{s:?}");
    }
}

/// Board 0.4 with the switch at 100 mA and large electrodes on moist skin.
fn strong(released: bool, mode: Mode) -> Rig {
    let mut r = Rig::ready();
    r.cmd(&format!("SET_MODE:{}", mode.code())).unwrap();
    r.board(Board::V04);
    if released {
        r.e.release_strong_range();
    }
    (r.skin, r.sense.strong, r.stage.strong) = (Skin::with(1.0, 0.7).under(8.0), true, true);
    r.run(0.001);
    r
}

#[test]
fn strong_current_is_for_muscles_on_a_released_board_only() {
    for (released, mode, runs) in [(false, Mode::E3, false), (true, Mode::S1, false), (true, Mode::P1, false), (true, Mode::E3, true)] {
        let mut r = strong(released, mode);
        r.run(0.01);
        assert_eq!(r.why(), if runs { Why::Nothing } else { Why::Range }, "{mode:?}");
        r.e.button(Button::Ok, r.now);
        r.run(3.0);
        assert_eq!(r.e.state() == State::Running, runs, "{mode:?}, released: {released}");
        assert!(runs || r.pulses.is_empty());
        assert!(runs || r.e.status(r.now).max_ua <= MAX_UA);
    }
}

#[test]
fn board_04_keeps_the_old_limits_until_the_switch_is_moved() {
    let mut r = strong(true, Mode::E3);
    (r.sense.strong, r.stage.strong) = (false, false);
    r.run(0.01);
    assert!(r.e.status(r.now).max_ua <= ceiling_ua(250));
}

#[test]
fn a_strong_session_starts_at_zero_and_stays_under_the_ceiling() {
    let mut r = strong(true, Mode::E3);
    r.e.button(Button::Ok, r.now);
    r.run(3.0);
    assert_eq!((r.e.state(), r.amp()), (State::Running, 0));
    let checks: Vec<u32> = r.pulses.iter().take(5).map(|(_, p)| p.ua()).collect();
    assert_eq!(checks, [PROBE_UA, CHECK_UA, CHECK_UA, 30_000, 100_000]);
    r.pulses.clear();
    let max = r.e.status(r.now).max_ua;
    assert!(max > 60_000 && max <= STRONG_MAX_UA, "{max}");
    for _ in 0..300 {
        r.e.rotate(1, r.now);
        r.run(0.02);
    }
    let most = r.pulses.iter().map(|(_, p)| p.ua()).max().unwrap();
    assert!(most > MAX_UA && most <= max, "{most}");
    assert_eq!(r.e.state(), State::Running);
}

#[test]
fn moving_the_switch_stops_a_session() {
    let mut r = strong(true, Mode::E3);
    r.e.button(Button::Ok, r.now);
    r.run(3.0);
    r.e.rotate(20, r.now);
    (r.sense.strong, r.stage.strong) = (false, false);
    r.run(0.002);
    assert_eq!((r.e.state(), r.why(), r.amp()), (State::Idle, Why::RangeMoved, 0));
}

#[test]
fn a_switch_that_moved_and_came_back_stops_a_session() {
    let mut r = strong(true, Mode::E3);
    r.e.button(Button::Ok, r.now);
    r.run(3.0);
    r.sense.moved = true;
    r.run(0.001);
    r.sense.moved = false;
    r.run(0.001);
    assert_eq!((r.e.state(), r.why(), r.amp()), (State::Idle, Why::RangeMoved, 0));
}

#[test]
fn strong_check_pulses_never_reach_skin() {
    // The relay has stuck: the "inner load" is a person.
    for moisture in [0.1, 0.4, 0.7, 1.0] {
        for contact in [0.3, 0.6, 1.0] {
            for area in [1.0, 4.0, 8.0, 14.0] {
                let mut r = strong(true, Mode::E3);
                r.e.button(Button::Ok, r.now);
                assert_eq!(r.e.state(), State::Checking);
                let mut skin = Skin::with(contact, moisture).under(area);
                for _ in 0..3_000 {
                    r.now += 1_000;
                    r.stage.advance(0.001, r.e.healthy());
                    r.e.tick(Sense { rail_mv: r.stage.rail_mv as u32, strong: true, ..Sense::GOOD }, r.now);
                    if r.e.state() != State::Checking {
                        break;
                    }
                    if let Some(p) = r.e.next_pulse(r.now) {
                        assert!(p.ua() <= CHECK_UA, "{} µA into skin {moisture} {contact} {area}", p.ua());
                        let s = skin.pulse(p, Board::V04, true);
                        r.e.measured(p, Some(s), r.now);
                    }
                }
                assert_eq!(r.why(), Why::SelfCheck);
            }
        }
    }
}

#[test]
fn a_switch_that_lies_is_caught_on_the_inner_load() {
    // It reads 30 mA, but the 100 mA resistor is in the circuit: about three
    // times the current flows, and the current reading hides it.
    let mut r = strong(true, Mode::E3);
    r.sense.strong = false;
    r.run(0.001);
    r.spoil = |_, s| Some(Sample { v_early_mv: s.v_early_mv * 3, v_late_mv: s.v_late_mv * 3, v_minus_mv: s.v_minus_mv * 3, ..s });
    r.stage.strong = false;
    r.e.button(Button::Ok, r.now);
    r.run(3.0);
    assert_eq!(r.why(), Why::SelfCheck);
}

#[test]
fn every_board_measures_what_it_sets() {
    for (board, strong, top) in [(Board::V03, false, MAX_UA), (Board::V04, false, MAX_UA), (Board::V04, true, STRONG_MAX_UA)] {
        let scale = board.scale(strong);
        for ua in (500..=top).step_by(500) {
            let code = scale.dac_code(ua);
            // The top of 0.3 is the end of its DAC, a hair below 30 mA.
            let out = code as f64 * 3.3e9 / 4_095.0 / scale.set_mohm as f64;
            assert!(out <= ua as f64 && ua as f64 - out < 130.0, "{board:?} {ua} {out}");
            let counts = (out * scale.sense_mohm as f64 / 3.3e9 * 4_095.0) as u16;
            assert!(scale.sense_ua(counts).abs_diff(ua) < 180, "{board:?} {ua}");
        }
    }
}

#[test]
fn firmware_for_one_board_refuses_the_other() {
    // The supply is read through different dividers.
    for (firmware, board, mv) in [(Board::V03, Board::V04, 70_000u32), (Board::V04, Board::V03, 24_000)] {
        let (up, down) = board.scale(false).rail;
        let counts = (mv * down / up * 4_095 / 3_300) as u16;
        let seen = firmware.scale(false).rail_mv(counts);
        assert!(!firmware.rail_mv().contains(&seen), "{firmware:?} sees {seen} mV on {board:?}");
    }
}

/// Clinician mode of the app: the device itself holds the lower limit.
#[test]
fn a_delicate_place_only_ever_takes_current_away() {
    let mut r = Rig::ready();
    let plain = r.e.status(0).max_ua;
    for (line, max) in [("SET_CARE:10", 10_000), ("SET_CARE:5", 5_000), ("SET_CARE:0", plain)] {
        r.cmd(line).unwrap();
        assert_eq!(r.e.status(0).max_ua, max);
    }
    for line in ["SET_CARE:30", "SET_CARE:7", "SET_CARE:", "SET_CARE:-5", "SET_CARE"] {
        assert_eq!(r.cmd(line), Err(CommandError::Bad), "{line}");
    }
    // Tiny electrodes already allow less than 10 mA here: that must not grow.
    r.cmd("SET_SIZE:0").unwrap();
    r.cmd("SET_MODE:P1").unwrap();
    let small = r.e.status(0).max_ua;
    r.cmd("SET_CARE:10").unwrap();
    assert!(small < 10_000 && r.e.status(0).max_ua == small);
    r.cmd("SET_SIZE:4").unwrap();
    // Neither another program nor the knob gets past it.
    for mode in Mode::ALL {
        r.cmd(&Command::SetMode(mode).encode()).unwrap();
        assert!(r.e.status(0).max_ua <= 10_000, "{mode:?}");
    }
    r.cmd("SET_MODE:S1").unwrap();
    r.cmd("SET_CARE:5").unwrap();
    r.e.button(Button::Ok, r.now);
    r.run(2.0);
    r.e.rotate(100, r.now);
    assert_eq!(r.amp(), 5_000);
    assert_eq!(r.cmd("SET_CARE:0"), Err(CommandError::Busy));
    r.pulses.clear();
    r.run(2.0);
    assert!(!r.pulses.is_empty() && r.pulses.iter().all(|(_, p)| p.ua() <= 5_000));
}

#[test]
fn a_delicate_place_closes_the_strong_range_too() {
    let mut r = Rig::ready();
    r.board(Board::V04);
    r.e.release_strong_range();
    r.sense.strong = true;
    r.run(0.1);
    r.cmd("SET_MODE:E3").unwrap();
    r.cmd("SET_CARE:10").unwrap();
    assert!(r.e.status(r.now).max_ua <= 10_000);
}
