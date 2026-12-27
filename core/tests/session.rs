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
    for junk in ["", "START:1", "SET_AMP", "SET_AMP:", "SET_AMP:-1", "SET_AMP:30.1", "SET_AMP:300", "SET_AMP:1e1", "SET_AMP:5.55", "SET_AMP:+5",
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
    let set = last;
    r.skin.contact = 0.5; // contact improves a little, nobody touches the knob
    r.run(1.0);
    assert!(r.amp() <= set, "the current must not rise by itself");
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
        assert!(r.pulses.windows(2).all(|w| w[1].0 - w[0].0 <= 102_000), "{m:?}");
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
        state: State::Confirm, why: Why::NotConfirmed, mode: Mode::E1, amp_ua: 30_000, max_ua: 30_000, width_us: 300, hz: 150,
        z_ohm: Some(9_999_999), rs_ohm: Some(9_999_999), battery: 100, left_s: 1_200, minutes: 20, settled: true,
        sound: Volume::NoClicks, lang: Lang::Uk, rest: true,
    };
    assert_eq!(Status::parse(&s.encode()), Some(s), "{} bytes", s.encode().len());
}
