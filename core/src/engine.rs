//! The session state machine and the feedback loop.
//!
//! One rule shapes everything here: **the device may lower or stop the current
//! by itself; only a person may raise it.** `raise` has exactly two callers,
//! the encoder and a phone command that is limited to one small step.
use crate::{board::{Board, Range}, limits::*, modes::{Beat, Burst}, muscle, pairing::Guard, protocol::*, screen::Page, settings::*, Sound};

macro_rules! coded {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($(#[$vm])* $v),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
            pub const fn code(self) -> &'static str { match self { $($name::$v => $s),+ } }
            pub fn parse(s: &str) -> Option<Self> { Self::ALL.iter().copied().find(|v| v.code() == s) }
        }
    };
}

coded!(State {
    Idle = "IDLE",
    /// A phone asked to start; waiting for a press on the device itself.
    Confirm = "CONFIRM",
    /// Electrodes disconnected; the output stage drives a resistor inside.
    Checking = "CHECK",
    /// Weak test pulses only, until contact is good and steady.
    Probing = "PROBE",
    Running = "RUN",
    /// Reading a muscle: no current, no supply, electrodes of the output let go.
    Listening = "LISTEN",
    /// Latched off until the fault is acknowledged (or power is cycled).
    Fault = "FAULT",
});

coded!(
/// Why the device is in its present state.
Why {
    Nothing = "-",
    Stopped = "STOPPED",
    TimeUp = "TIME_UP",
    NoContact = "NO_CONTACT",
    Touching = "TOUCHING",
    Jump = "JUMP",
    LinkLost = "LINK_LOST",
    NotConfirmed = "NOT_CONFIRMED",
    Usb = "USB",
    BatteryLow = "BATTERY",
    /// The switch of the output stage does not fit the chosen program.
    Range = "RANGE",
    /// It was moved during a session.
    RangeMoved = "RANGE_MOVED",
    Rail = "RAIL",
    HardwareTrip = "HW_TRIP",
    OverCurrent = "OVERCURRENT",
    Imbalance = "IMBALANCE",
    NoReading = "NO_READING",
    SelfCheck = "SELF_CHECK",
    Switch = "SWITCH",
});

/// Conditions that latch the output off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    HardwareTrip,
    OverCurrent,
    Imbalance,
    NoReading,
    Rail,
    SelfCheck,
    /// The reversed phase does not reach the skin.
    Switch,
}

impl Fault {
    const fn why(self) -> Why {
        match self {
            Fault::HardwareTrip => Why::HardwareTrip,
            Fault::OverCurrent => Why::OverCurrent,
            Fault::Imbalance => Why::Imbalance,
            Fault::NoReading => Why::NoReading,
            Fault::Rail => Why::Rail,
            Fault::SelfCheck => Why::SelfCheck,
            Fault::Switch => Why::Switch,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Menu,
    Back,
    /// Encoder press.
    Ok,
}

/// What a button on a page asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Wish {
    Nothing,
    Start,
    Listen,
}

/// One biphasic pulse: `ua` for `width_us`, a gap, then the exact mirror.
/// Fields are private so that only the engine can create one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pulse {
    ua: u32,
    width_us: u16,
    probe: bool,
}

impl Pulse {
    pub const fn ua(&self) -> u32 { self.ua }
    pub const fn width_us(&self) -> u16 { self.width_us }
    pub const fn is_probe(&self) -> bool { self.probe }
}

/// What was measured during one pulse.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Sample {
    pub i_plus_ua: u32,
    pub i_minus_ua: u32,
    /// Voltage between the electrodes at the start and the end of phase one.
    pub v_early_mv: u32,
    pub v_late_mv: u32,
    /// The reversed voltage at the end of phase two.
    pub v_minus_mv: u32,
}

/// Slow supervision signals.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sense {
    pub battery_mv: u32,
    pub rail_mv: u32,
    pub usb: bool,
    pub trip: bool,
    /// The switch of board 0.4 stands at 100 mA.
    pub strong: bool,
    /// The switch moved since the last look, even if it has come back.
    pub moved: bool,
}

impl Sense {
    pub const GOOD: Sense = Sense { battery_mv: 3_900, rail_mv: 24_000, usb: false, trip: false, strong: false, moved: false };
}

/// Steps of the self-check, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Check {
    /// The external cut-off gets no signal and must remove the supply.
    Cut,
    Restore,
    Pulses,
}

/// A visit to the inner load in the middle of a session, with the time each
/// step lasts until.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Aside {
    Leaving(u64),
    Returning(u64),
}

pub struct Engine {
    pub(crate) settings: Settings,
    pub(crate) page: Page,
    /// Contraindications acknowledged since power-up.
    pub(crate) ready: bool,
    state: State,
    why: Why,
    amp_ua: u32,
    /// The level the person chose and that has really flowed since.
    goal_ua: u32,
    /// When the skin last let through too little.
    short_us: u64,
    returned_us: u64,
    sense: Sense,
    entered_us: u64,
    /// Therapy time already used, so that a lost contact does not refill it.
    used_us: u64,
    resumed_us: u64,
    next_pulse_us: u64,
    good_probes: u8,
    bad_pulses: u8,
    remote: bool,
    heard_us: u64,
    raised_us: u64,
    z: Option<u32>,
    rs: Option<u32>,
    /// Start of the program's cycle: contraction first, then rest.
    cycle_us: u64,
    /// When the next real pulse is due while test pulses fill the gaps.
    beat_us: u64,
    /// Running averages, one for real pulses and one for test pulses.
    average: [Option<Average>; 2],
    cued: bool,
    rested: bool,
    warned_time: bool,
    warned_battery: bool,
    trend: Trend,
    sound: Option<Sound>,
    dirty: bool,
    guard: Guard,
    check: Check,
    self_check: bool,
    aside: Option<Aside>,
    recheck_us: u64,
    pub(crate) inner: bool,
    pub(crate) hidden: bool,
    /// Forgotten when the power goes, like the acknowledgement of the warnings.
    care: Option<u8>,
    board: Board,
    /// Its strong range has passed the bench test and may be used.
    strong_released: bool,
    /// Where the switch stood when the session began.
    strong: bool,
    meter: muscle::Meter,
}

impl Engine {
    pub fn new(settings: Settings, board: Board) -> Engine {
        Engine {
            settings,
            page: Page::Splash,
            ready: false,
            state: State::Idle,
            why: Why::Nothing,
            amp_ua: 0,
            goal_ua: 0,
            short_us: 0,
            returned_us: 0,
            sense: Sense { rail_mv: *board.rail_mv().start(), ..Sense::GOOD },
            entered_us: 0,
            used_us: 0,
            resumed_us: 0,
            next_pulse_us: 0,
            good_probes: 0,
            bad_pulses: 0,
            remote: false,
            heard_us: 0,
            raised_us: 0,
            z: None,
            rs: None,
            cycle_us: 0,
            beat_us: 0,
            average: [None; 2],
            cued: false,
            rested: false,
            warned_time: false,
            warned_battery: false,
            trend: Trend::new(),
            sound: None,
            dirty: false,
            guard: Guard::default(),
            check: Check::Cut,
            self_check: true,
            aside: None,
            recheck_us: 0,
            inner: false,
            hidden: false,
            care: None,
            board,
            strong_released: false,
            strong: false,
            meter: muscle::Meter::new(),
        }
    }

    // ---- what the outside may look at ------------------------------------

    pub fn state(&self) -> State { self.state }
    pub fn settings(&self) -> &Settings { &self.settings }
    /// A code for the phone covers whatever page was open.
    pub fn page(&self) -> Page { self.guard.code().map_or(self.page, Page::Code) }
    pub fn take_sound(&mut self) -> Option<Sound> {
        let rhythm = |s: &Sound| matches!(s, Sound::Click { .. } | Sound::Cue | Sound::Rest);
        self.sound.take().filter(|s| self.settings.sound.allows(*s) && !(self.hidden && rhythm(s)))
    }
    fn say(&mut self, s: Sound) {
        if self.sound.is_none_or(|old| s.rank() >= old.rank()) {
            self.sound = Some(s);
        }
    }
    /// Settings to store, once, and only while the output is off: writing
    /// flash stalls the processor.
    pub fn take_unsaved(&mut self) -> Option<Settings> {
        let quiet = matches!(self.state, State::Idle | State::Fault);
        (quiet && core::mem::take(&mut self.dirty)).then_some(self.settings)
    }
    pub fn output_on(&self) -> bool { matches!(self.state, State::Checking | State::Probing | State::Running) }
    /// Whether the relay should connect the electrodes. Pulses wait for it.
    pub fn electrodes_on(&self) -> bool {
        self.on_body() && !self.inner && !matches!(self.aside, Some(Aside::Leaving(_)))
    }
    fn on_body(&self) -> bool { matches!(self.state, State::Probing | State::Running) }
    /// For a breadboard without the relay and the internal load.
    pub(crate) fn has_self_check(&self) -> bool { self.self_check }
    pub fn skip_self_check(&mut self) { self.self_check = false; }
    pub fn release_strong_range(&mut self) { self.strong_released = true; }
    pub fn board(&self) -> Board { self.board }
    pub fn listening(&self) -> bool { self.state == State::Listening }

    pub fn status(&self, now_us: u64) -> Status {
        let p = &self.settings.now;
        Status {
            state: self.state,
            why: self.why,
            mode: p.mode,
            amp_ua: self.amp_ua,
            goal_ua: self.goal_ua.max(self.amp_ua),
            max_ua: self.ceiling_ua(),
            strong: self.sense.strong,
            width_us: p.width_us,
            hz: p.hz,
            z_ohm: self.z,
            rs_ohm: self.rs,
            battery: self.battery_percent(),
            left_s: self.left_s(now_us),
            minutes: p.minutes,
            settled: self.trend.settled,
            sound: self.settings.sound,
            lang: self.settings.lang,
            size: self.settings.size,
            care: self.care,
            inner: self.inner,
            hidden: self.hidden,
            can_listen: self.board.has_muscle_input(),
            muscle: self.listening().then(|| self.meter.reading()),
            rest: self.amp_ua > 0 && self.burst(now_us).is_some_and(|(b, t)| b.rests(t)),
        }
    }

    fn range(&self) -> Range {
        let p = &self.settings.now;
        self.board.range(self.sense.strong && self.strong_released, p.mode.group(), p.mode.rates(p.hz).1)
    }

    fn ceiling_ua(&self) -> u32 {
        let own = self.settings.ceiling_ua(self.range());
        self.care.map_or(own, |ma| own.min(ma as u32 * 1_000))
    }

    fn cycle_ms(&self, now: u64) -> u32 { (now.saturating_sub(self.cycle_us) / 1_000) as u32 }

    /// The rhythm of contractions and the place in it, while it is running.
    fn burst(&self, now: u64) -> Option<(Burst, u32)> {
        let b = self.settings.now.mode.burst().filter(|_| self.state == State::Running)?;
        Some((b, self.cycle_ms(now)))
    }

    fn battery_percent(&self) -> u8 {
        let mv = self.sense.battery_mv.clamp(BATT_EMPTY_MV, BATT_FULL_MV) - BATT_EMPTY_MV;
        (mv * 100 / (BATT_FULL_MV - BATT_EMPTY_MV)) as u8
    }

    fn total_used_us(&self, now: u64) -> u64 {
        self.used_us + if self.state == State::Running { now.saturating_sub(self.resumed_us) } else { 0 }
    }

    fn left_s(&self, now: u64) -> u16 {
        let whole = self.settings.now.minutes as u64 * 60_000_000;
        whole.saturating_sub(self.total_used_us(now)).div_ceil(1_000_000) as u16
    }

    // ---- transitions -----------------------------------------------------

    fn enter(&mut self, state: State, why: Why, now: u64) {
        self.used_us = self.total_used_us(now);
        if self.state == State::Running && self.amp_ua > 0 {
            self.settings.last_ua = self.amp_ua.min(u16::MAX as u32) as u16;
            self.dirty = true;
        }
        self.state = state;
        self.why = why;
        self.entered_us = now;
        // Every change of state starts again from zero current.
        (self.amp_ua, self.goal_ua) = (0, 0);
        self.good_probes = 0;
        self.bad_pulses = 0;
        self.average = [None; 2];
        (self.cued, self.rested, self.aside) = (false, false, None);
        match state {
            State::Running => {
                (self.resumed_us, self.cycle_us, self.beat_us) = (now, now, now);
                self.recheck_us = now + RECHECK_US;
            }
            State::Checking => (self.check, self.next_pulse_us) = (Check::Cut, now),
            State::Probing => self.next_pulse_us = now + RELAY_US,
            State::Idle | State::Fault => {
                self.remote = false;
                self.z = None;
                self.rs = None;
            }
            State::Listening => self.meter = muscle::Meter::new(),
            State::Confirm => {}
        }
        if state != State::Idle {
            self.guard.withdraw();
            self.page = Page::Main;
        }
    }

    fn begin(&mut self, now: u64) {
        self.used_us = 0;
        self.strong = self.sense.strong;
        self.trend = Trend::new();
        self.warned_time = false;
        self.enter(if self.self_check { State::Checking } else { State::Probing }, Why::Nothing, now);
    }

    /// Needs no answer about contraindications: nothing flows into the body.
    fn listen(&mut self, now: u64) -> Result<(), CommandError> {
        if !self.board.has_muscle_input() {
            Err(CommandError::Unsupported)
        } else if self.state != State::Idle {
            Err(CommandError::Busy)
        } else if self.unpowered().is_some() {
            Err(CommandError::Blocked)
        } else {
            self.enter(State::Listening, Why::Nothing, now);
            Ok(())
        }
    }

    /// One reading of the muscle input, [`muscle::RATE_HZ`] times a second.
    pub fn heard(&mut self, uv: Option<f32>) {
        if self.listening() {
            self.meter.feed(uv);
        }
    }

    fn can_start(&self) -> Result<(), CommandError> {
        if !self.ready {
            Err(CommandError::NotReady)
        } else if self.state != State::Idle {
            Err(CommandError::Busy)
        } else if self.blocked().is_some() {
            Err(CommandError::Blocked)
        } else {
            Ok(())
        }
    }

    /// Conditions that forbid output but clear by themselves.
    fn blocked(&self) -> Option<Why> {
        // In the strong range the hardware lets through far more than a point
        // needs, so points wait until a person has moved the switch.
        let misfit = self.sense.strong && self.range() != crate::board::STRONG;
        self.unpowered().or(misfit.then_some(Why::Range))
    }

    fn unpowered(&self) -> Option<Why> {
        if self.sense.usb {
            Some(Why::Usb)
        } else if self.sense.battery_mv < BATT_EMPTY_MV {
            Some(Why::BatteryLow)
        } else {
            None
        }
    }

    pub fn stop(&mut self, now: u64) {
        if self.output_on() || matches!(self.state, State::Confirm | State::Listening) {
            self.enter(State::Idle, Why::Stopped, now);
            self.say(Sound::End);
        }
    }

    /// Whether to keep the external cut-off fed. A latched fault starves it,
    /// so that the supply goes away even if the output transistors no longer obey.
    /// The self-check does the same for a moment, to see that it works, and
    /// listening needs no supply at all.
    pub fn healthy(&self) -> bool {
        !matches!(self.state, State::Fault | State::Listening) && (self.state, self.check) != (State::Checking, Check::Cut)
    }

    pub fn fault(&mut self, fault: Fault, now: u64) {
        if self.state != State::Fault {
            self.enter(State::Fault, fault.why(), now);
            self.say(Sound::Alarm);
        }
    }

    /// False if the muscle is resting: the person would not feel the raise
    /// now, but would get all of it with the next contraction.
    fn may_raise(&self, now: u64) -> bool {
        self.amp_ua == 0 || !self.burst(now).is_some_and(|(b, t)| b.hides_a_raise(t))
    }

    fn raise(&mut self, by_ua: u32, now: u64) {
        if self.amp_ua == 0 {
            // Nobody has to wait for the next contraction to begin.
            (self.cycle_us, self.cued, self.rested) = (now, false, false);
        }
        self.amp_ua = (self.amp_ua + by_ua).min(self.ceiling_ua());
    }

    fn lower(&mut self, to_ua: u32) {
        self.amp_ua = self.amp_ua.min(to_ua);
        // Less is what the person wants: nothing may bring the rest back.
        self.goal_ua = self.amp_ua;
    }

    // ---- person at the device --------------------------------------------

    pub fn button(&mut self, button: Button, now: u64) {
        self.say(Sound::Key);
        if self.guard.code().is_some() {
            // The button only puts the code away.
            return self.guard.withdraw();
        }
        match self.state {
            // While current flows, every button means stop.
            State::Checking | State::Probing | State::Running | State::Listening => self.stop(now),
            State::Confirm => match button {
                Button::Ok if self.blocked().is_none() => self.begin(now),
                _ => self.stop(now),
            },
            State::Fault => {
                // A hardware trip clears only by removing the battery.
                if button == Button::Back && !self.sense.trip && self.why != Why::HardwareTrip {
                    self.enter(State::Idle, Why::Nothing, now);
                }
            }
            State::Idle => {
                match self.page_button(button) {
                    Wish::Start if self.can_start().is_ok() => self.begin(now),
                    Wish::Listen => { let _ = self.listen(now); }
                    _ => {}
                }
            }
        }
    }

    pub fn rotate(&mut self, clicks: i8, now: u64) {
        match self.state {
            State::Running if clicks > 0 => if self.may_raise(now) { self.raise(clicks as u32 * STEP_UA, now) },
            State::Running => {
                self.lower(self.amp_ua.saturating_sub(clicks.unsigned_abs() as u32 * STEP_UA))
            }
            State::Idle if self.guard.code().is_none() => self.page_rotate(clicks),
            _ => {}
        }
    }

    pub(crate) fn edit(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings;
        change(&mut self.settings);
        self.dirty |= before != self.settings;
    }

    // ---- person at the phone ---------------------------------------------

    /// One line from Bluetooth, where anybody may be talking. Everything needs
    /// the signature of the paired phone, except a stop: that is never wrong.
    pub fn line(&mut self, line: &str, random: u64, now: u64) -> Reply {
        if line == "STOP" {
            self.stop(now);
            return Reply::Refused(CommandError::Locked);
        }
        let result = match line.strip_prefix("HELLO:") {
            Some(n) => match u32::from_str_radix(n, 16) {
                Ok(_) if self.state != State::Idle => Err(CommandError::Busy),
                Ok(nonce) => self.guard.offer(nonce, random, now).map(Reply::Salt),
                Err(_) => Err(CommandError::Bad),
            },
            None => self.guard.check(line, now).and_then(Command::parse).and_then(|c| {
                self.command(c, now).map(|()| if c == Command::Ping { Reply::Quiet } else { Reply::Done })
            }),
        };
        result.unwrap_or_else(Reply::Refused)
    }

    /// A command that is known to come from the person.
    pub fn command(&mut self, command: Command, now: u64) -> Result<(), CommandError> {
        use CommandError::*;
        self.heard_us = now;
        let idle = self.state == State::Idle;
        let when_idle = |ok: bool| if ok { Ok(()) } else { Err(Busy) };
        match command {
            Command::Ping | Command::GetStatus => {}
            Command::Stop => self.stop(now),
            Command::Start => {
                self.can_start()?;
                self.enter(State::Confirm, Why::Nothing, now);
                self.remote = true;
                self.say(Sound::Key);
            }
            Command::SetAmp(ua) => {
                if self.state != State::Running {
                    return Err(Busy);
                }
                if ua <= self.amp_ua {
                    self.lower(ua);
                } else {
                    let step = ua - self.amp_ua;
                    if step > STEP_UA || now < self.raised_us + REMOTE_RAISE_GAP_US {
                        return Err(TooFast);
                    }
                    if ua > self.ceiling_ua() {
                        return Err(Bad);
                    }
                    if !self.may_raise(now) {
                        return Err(Resting);
                    }
                    self.raised_us = now;
                    // From here on the session depends on this phone.
                    self.remote = true;
                    self.raise(step, now);
                }
            }
            Command::SetMode(mode) => {
                when_idle(idle)?;
                self.edit(|s| {
                    let minutes = s.now.minutes;
                    s.now = Profile { minutes, ..Profile::preset(mode) };
                });
            }
            Command::SetWidth(v) => {
                when_idle(idle)?;
                self.edit(|s| s.now.width_us = v);
            }
            Command::SetFreq(v) => {
                when_idle(idle && !self.settings.now.mode.rate_is_fixed())?;
                self.edit(|s| s.now.hz = v);
            }
            Command::SetTime(v) => {
                when_idle(idle)?;
                self.edit(|s| s.now.minutes = v);
            }
            Command::SetSound(v) => self.edit(|s| s.sound = v),
            Command::SetLang(v) => self.edit(|s| s.lang = v),
            Command::SetSize(v) => {
                when_idle(idle)?;
                self.edit(|s| s.size = v);
            }
            Command::SetCare(v) => {
                when_idle(idle)?;
                self.care = v;
            }
            Command::SetInner(v) => {
                when_idle(idle && self.self_check)?;
                self.inner = v;
            }
            Command::SetHidden(v) => {
                when_idle(idle)?;
                self.hidden = v;
            }
            Command::Listen => self.listen(now)?,
            Command::SaveProfile(n) => {
                when_idle(idle)?;
                self.edit(|s| s.slots[n as usize - 1] = s.now);
            }
            Command::LoadProfile(n) => {
                when_idle(idle)?;
                self.edit(|s| s.now = s.slots[n as usize - 1]);
            }
        }
        Ok(())
    }

    // ---- hardware --------------------------------------------------------

    /// Supervision. Call every few milliseconds.
    pub fn tick(&mut self, sense: Sense, now: u64) {
        self.sense = sense;
        self.guard.tick(now);
        if sense.trip {
            self.fault(Fault::HardwareTrip, now);
        }
        if self.output_on() || matches!(self.state, State::Confirm | State::Listening) {
            let moved = self.output_on() && (sense.moved || sense.strong != self.strong);
            let why = if self.listening() { self.unpowered() } else if moved { Some(Why::RangeMoved) } else { self.blocked() };
            if let Some(why) = why {
                self.enter(State::Idle, why, now);
                self.say(Sound::Alarm);
            }
        }
        if (self.on_body() || (self.state, self.check) == (State::Checking, Check::Pulses)) && !self.board.rail_mv().contains(&sense.rail_mv) {
            self.fault(Fault::Rail, now);
        }
        if self.remote && self.output_on() && now > self.heard_us + LINK_TIMEOUT_US {
            self.enter(State::Idle, Why::LinkLost, now);
            self.say(Sound::Alarm);
        }
        if sense.battery_mv < BATT_LOW_MV && !self.warned_battery {
            self.warned_battery = true;
            self.say(Sound::BatteryLow);
        }
        self.announce(now);
        let waited = now.saturating_sub(self.entered_us);
        match self.state {
            State::Confirm if waited > CONFIRM_TIMEOUT_US => {
                self.enter(State::Idle, Why::NotConfirmed, now)
            }
            State::Checking => {
                let up = self.board.rail_mv().contains(&sense.rail_mv);
                match self.check {
                    Check::Cut if sense.rail_mv < RAIL_OFF_MV => (self.check, self.entered_us) = (Check::Restore, now),
                    Check::Restore if up => (self.check, self.next_pulse_us) = (Check::Pulses, now + RELAY_US),
                    Check::Cut | Check::Restore if waited > CUTOFF_TIMEOUT_US => self.fault(Fault::SelfCheck, now),
                    _ => {}
                }
            }
            State::Probing if waited > PROBE_TIMEOUT_US => {
                let why = if self.why == Why::Touching { Why::Touching } else { Why::NoContact };
                self.enter(State::Idle, why, now);
                self.say(Sound::End);
            }
            State::Listening if waited > LISTEN_TIMEOUT_US => {
                self.enter(State::Idle, Why::TimeUp, now);
                self.say(Sound::End);
            }
            State::Running if self.left_s(now) == 0 => {
                self.enter(State::Idle, Why::TimeUp, now);
                self.say(Sound::End);
            }
            State::Idle => {
                // Show a blocking condition as soon as it exists, and drop it
                // from the screen as soon as it is gone.
                match self.blocked() {
                    Some(why) => self.why = why,
                    None if matches!(self.why, Why::Usb | Why::BatteryLow | Why::Range) => self.why = Why::Nothing,
                    None => {}
                }
            }
            _ => {}
        }
    }

    /// Sounds that follow the clock.
    fn announce(&mut self, now: u64) {
        if self.state != State::Running {
            return;
        }
        // With no current set there is no contraction to announce.
        if let Some((b, t)) = self.burst(now).filter(|_| self.amp_ua > 0) {
            let (cue, rest) = (b.cues(t), b.rests(t));
            if cue && !self.cued {
                self.say(Sound::Cue);
            } else if rest && !self.rested && b.has_cue() {
                self.say(Sound::Rest);
            }
            (self.cued, self.rested) = (cue, rest);
        }
        if !self.warned_time && self.settings.now.minutes > 1 && self.left_s(now) <= 60 {
            self.warned_time = true;
            self.say(Sound::LastMinute);
        }
    }

    /// The pulse to emit now, if one is due.
    pub fn next_pulse(&mut self, now: u64) -> Option<Pulse> {
        if !self.output_on() || now < self.next_pulse_us {
            return None;
        }
        let probe = Pulse { ua: PROBE_UA, width_us: PROBE_WIDTH_US, probe: true };
        if self.state == State::Checking {
            if self.check != Check::Pulses {
                return None;
            }
            self.next_pulse_us = now + 1_000_000 / CHECK_HZ as u64;
            let first_strong = CHECK_PULSES as usize - CHECK_STRONG_UA.len();
            let ua = match self.good_probes as usize {
                0 => PROBE_UA,
                n if self.strong && n >= first_strong => CHECK_STRONG_UA[(n - first_strong).min(1)],
                _ => CHECK_UA,
            };
            return Some(Pulse { ua, ..probe });
        }
        if let Some(due) = self.recheck(now) {
            return due.then_some(Pulse { ua: CHECK_UA, ..probe });
        }
        let p = self.settings.now;
        let (pulse, hz) = if self.state == State::Running {
            let Beat { hz, envelope } = p.mode.beat(p.hz, self.cycle_ms(now));
            let ua = (self.amp_ua * envelope as u32 / 100).min(self.ceiling_ua());
            let real = Pulse { ua, width_us: p.width_us, probe: false };
            if ua < PROBE_UA {
                (probe, PROBE_HZ)
            } else if hz >= SLOW_HZ {
                self.beat_us = now;
                (real, hz)
            } else if now + SLOT_US / 2 >= self.beat_us {
                let period = 1_000_000 / hz.max(SLOWEST_HZ) as u64;
                self.beat_us = (self.beat_us + period).max(now + period * 3 / 4);
                (real, SLOW_HZ)
            } else {
                (probe, SLOW_HZ)
            }
        } else {
            (probe, PROBE_HZ)
        };
        let period = 1_000_000 / hz.clamp(MIN_HZ, MAX_HZ) as u64;
        // Keep the rhythm, but never try to catch up on missed pulses.
        self.next_pulse_us = (self.next_pulse_us + period).max(now + period * 3 / 4);
        if !pulse.probe {
            self.say(Sound::Click { volume: (pulse.ua * 100 / MAX_UA).min(100) as u8 });
        }
        Some(pulse)
    }

    /// Whether the check pulse is due, while the output visits the inner load.
    fn recheck(&mut self, now: u64) -> Option<bool> {
        if self.state != State::Running || self.inner || !self.self_check {
            return None;
        }
        match self.aside {
            None => {
                let calm = self.burst(now).is_none_or(|(b, t)| b.rests(t)) || now >= self.recheck_us + RECHECK_WAITS_US;
                if now < self.recheck_us || !calm {
                    return None;
                }
                self.aside = Some(Aside::Leaving(now + RELAY_US));
                Some(false)
            }
            Some(Aside::Leaving(until)) => Some(now >= until),
            Some(Aside::Returning(until)) if now < until => Some(false),
            Some(Aside::Returning(_)) => {
                (self.aside, self.recheck_us) = (None, now + RECHECK_US);
                None
            }
        }
    }

    /// Feedback. Call once after every pulse, with `None` if measuring failed.
    pub fn measured(&mut self, pulse: Pulse, sample: Option<Sample>, now: u64) {
        if !self.output_on() {
            return;
        }
        let Some(s) = sample else {
            return self.count_bad(Fault::NoReading, now);
        };
        if self.state == State::Checking || self.aside.is_some() {
            return self.checked(pulse, s, now);
        }
        let largest = s.i_plus_ua.max(s.i_minus_ua);
        // More current than asked for means the regulator has failed: no retry.
        if largest > pulse.ua + (pulse.ua / 4 + 1_000).min(EXCESS_MAX_UA) {
            return self.fault(Fault::OverCurrent, now);
        }
        // Hardly any current means nothing is connected.
        if largest < pulse.ua / 5 {
            self.z = None;
            self.rs = None;
            return self.lost(Why::NoContact, now);
        }
        // Both phases last equally long, so comparing currents compares charge.
        let gap = s.i_plus_ua.abs_diff(s.i_minus_ua);
        if gap > IMBALANCE_FLOOR_UA && gap * 100 > largest * IMBALANCE_PERCENT {
            return self.count_bad(Fault::Imbalance, now);
        }
        // A shorted switch lets the current bypass the skin, and then both
        // currents still look right. The series part of the skin shows its
        // voltage in either direction, whatever its capacitance does.
        if s.v_minus_mv * 2 + CHECK_FLOOR_MV < s.v_early_mv {
            return self.count_bad(Fault::Switch, now);
        }
        self.bad_pulses = 0;

        // The skin's resistance uses up the supply before the set current is
        // reached. Left alone, the current would leap to the setting as soon as
        // contact improves, so the setting comes down to what really flows.
        if !pulse.probe && largest + SHORTFALL_FLOOR_UA < pulse.ua && largest * 100 < pulse.ua * (100 - SHORTFALL_PERCENT) {
            let flows = self.amp_ua as u64 * largest as u64 / pulse.ua as u64;
            self.amp_ua = (flows as u32 / STEP_UA * STEP_UA).clamp(STEP_UA, self.amp_ua.max(STEP_UA));
            self.short_us = now;
        } else if !pulse.probe && (largest + SHORTFALL_FLOOR_UA >= pulse.ua || largest * 100 >= pulse.ua * (100 - REACHED_PERCENT)) {
            self.keep_level(pulse, now);
        }

        let ohm = |mv: u32| (mv as u64 * 1_000 / s.i_plus_ua.max(1) as u64) as u32;
        let z = ohm(s.v_late_mv);
        self.z = Some(z);
        self.rs = Some(ohm(s.v_early_mv));
        if z > OPEN_OHM {
            return self.lost(Why::NoContact, now);
        }
        if z < SHORT_OHM {
            return self.lost(Why::Touching, now);
        }

        // Skin resistance depends on the current, and the reading on the phase
        // width, so only similar pulses are compared.
        let slot = pulse.probe as usize;
        let average = match self.average[slot] {
            Some(a) if a.like.width_us == pulse.width_us && a.like.ua.abs_diff(pulse.ua) * 4 <= a.like.ua && now <= a.at_us + AVERAGE_KEEPS_US => {
                if (z * 16).abs_diff(a.z16) * 100 > a.z16 * JUMP_PERCENT {
                    return self.lost(Why::Jump, now);
                }
                Average { z16: a.z16 - a.z16 / 16 + z, at_us: now, ..a }
            }
            _ => Average { z16: z * 16, like: pulse, at_us: now },
        };
        self.average[slot] = Some(average);

        if self.state == State::Probing {
            self.good_probes += 1;
            if self.good_probes >= PROBES_NEEDED {
                self.enter(State::Running, Why::Nothing, now);
                self.say(Sound::Ready);
            }
        } else if self.trend.push(average.z16 / 16, pulse, self.total_used_us(now)) {
            self.say(Sound::Settled);
        }
    }

    /// The pulse had all its current. Remembers the person's level, or takes one
    /// slow step back to it after the skin has been too dry for a while. A
    /// sudden change of contact never gets here: it starts again from zero.
    fn keep_level(&mut self, pulse: Pulse, now: u64) {
        if self.amp_ua >= self.goal_ua {
            if pulse.ua == self.amp_ua {
                self.goal_ua = self.amp_ua;
            }
        } else if self.may_raise(now) && now >= self.short_us + RETURN_CALM_US && now >= self.returned_us + RETURN_STEP_US {
            self.amp_ua = (self.amp_ua + STEP_UA).min(self.goal_ua).min(self.ceiling_ua());
            self.returned_us = now;
        }
    }

    /// One pulse of the self-check, into the known resistor.
    fn checked(&mut self, pulse: Pulse, s: Sample, now: u64) {
        let near = |got: u32, want: u32, floor: u32| got.abs_diff(want) <= want * CHECK_PERCENT / 100 + floor;
        let mv = pulse.ua * self.board.check_ohm() / 1_000;
        let good = [s.i_plus_ua, s.i_minus_ua].into_iter().all(|i| near(i, pulse.ua, IMBALANCE_FLOOR_UA))
            && [s.v_late_mv, s.v_minus_mv].into_iter().all(|v| near(v, mv, CHECK_FLOOR_MV))
            // The voltage on skin keeps rising while the outer layer charges, on
            // a resistor it stands still. Asked before the strong pulses.
            && (!self.strong || s.v_early_mv.abs_diff(s.v_late_mv) <= mv * CHECK_FLAT_PERCENT / 100 + CHECK_FLAT_FLOOR_MV);
        if !good {
            return self.count_bad(Fault::SelfCheck, now);
        }
        self.bad_pulses = 0;
        if self.aside.is_some() {
            self.aside = Some(Aside::Returning(now + RELAY_US));
            return;
        }
        self.good_probes += 1;
        if self.good_probes >= CHECK_PULSES {
            self.enter(State::Probing, Why::Nothing, now);
        }
    }

    fn count_bad(&mut self, fault: Fault, now: u64) {
        self.bad_pulses += 1;
        if self.bad_pulses >= BAD_PULSES {
            self.fault(fault, now);
        }
    }

    /// Contact is lost or doubtful: back to weak test pulses and zero current.
    fn lost(&mut self, why: Why, now: u64) {
        if self.state == State::Running {
            self.enter(State::Probing, why, now);
            self.say(Sound::ContactLost);
        } else {
            self.why = why;
            self.good_probes = 0;
            self.average = [None; 2];
        }
    }
}

/// Time between pulses while test pulses fill the gaps.
const SLOT_US: u64 = 1_000_000 / SLOW_HZ as u64;
/// An older average says nothing about the present contact.
const AVERAGE_KEEPS_US: u64 = 2_000_000;

/// Running average of Z in 1/16 Ω, and the pulse it was taken with.
#[derive(Clone, Copy)]
struct Average {
    z16: u32,
    like: Pulse,
    at_us: u64,
}

/// Watches for the resistance to drift and then level off. A sign that the
/// skin has changed, not evidence of any treatment effect.
struct Trend {
    ring: [u32; SETTLE_WINDOW_S],
    count: usize,
    last_s: u64,
    level_ua: u32,
    first: u32,
    settled: bool,
}

impl Trend {
    const fn new() -> Trend {
        Trend { ring: [0; SETTLE_WINDOW_S], count: 0, last_s: 0, level_ua: 0, first: 0, settled: false }
    }

    /// True exactly once, when the resistance settles.
    fn push(&mut self, z: u32, pulse: Pulse, used_us: u64) -> bool {
        if pulse.probe || self.settled {
            return false;
        }
        // A changed current restarts the comparison (ramps restart it too).
        if self.level_ua != pulse.ua {
            *self = Trend { level_ua: pulse.ua, last_s: used_us / 1_000_000, first: z, ..Trend::new() };
            return false;
        }
        let s = used_us / 1_000_000;
        if s == self.last_s {
            return false;
        }
        self.last_s = s;
        self.ring[self.count % SETTLE_WINDOW_S] = z;
        self.count += 1;
        if self.count < SETTLE_WINDOW_S {
            return false;
        }
        let (lo, hi) = self.ring.iter().fold((u32::MAX, 0), |(l, h), v| (l.min(*v), h.max(*v)));
        self.settled = (hi - lo) * 100 <= hi * SETTLE_PERCENT
            && z.abs_diff(self.first) * 100 >= self.first * SETTLE_MIN_CHANGE_PERCENT;
        self.settled
    }
}
