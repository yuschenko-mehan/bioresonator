//! Text protocol over the JDY-23 Bluetooth UART (service FFE0, characteristic FFE1).
//!
//! One command per line. Current is in milliamperes, because the output stage
//! regulates current; the volts in the first spec no longer apply.
use crate::{engine::*, limits::*, muscle::{Reading, Step}, Lang, Mode, Size, Volume};
use core::fmt::Write;
use heapless::String;

/// Room for the longest status, or for a command with its signature.
pub type Line = String<LINE>;
const LINE: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Ping,
    GetStatus,
    Start,
    Stop,
    SetAmp(u32),
    SetMode(Mode),
    SetWidth(u16),
    SetFreq(u16),
    SetTime(u8),
    SetSound(Volume),
    SetLang(Lang),
    SetSize(Size),
    /// A lower ceiling for a delicate place, one of `CARE_MA`, or none.
    SetCare(Option<u8>),
    /// Imitate the body: run on the load inside, electrodes disconnected.
    SetInner(bool),
    /// Keep the program off the screen while two of them are compared blindly.
    SetHidden(bool),
    /// Read a muscle, with the output off.
    Listen,
    SaveProfile(u8),
    LoadProfile(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommandError {
    /// Not a command, or a value outside the limits.
    Bad,
    /// Not allowed in the present state.
    Busy,
    /// Contraindications have not been acknowledged on the device.
    NotReady,
    /// A raise was too large or came too soon.
    TooFast,
    /// The muscle rests: a raise now would come as a surprise later.
    Resting,
    /// USB is connected or a fault is latched.
    Blocked,
    /// Arbitrary waves are deliberately not implemented.
    Unsupported,
    /// The phone has not shown that it knows the code on the screen.
    Locked,
}

impl CommandError {
    pub const ALL: [CommandError; 8] =
        [Self::Bad, Self::Busy, Self::NotReady, Self::TooFast, Self::Resting, Self::Blocked, Self::Unsupported, Self::Locked];
    pub const fn code(self) -> &'static str {
        match self {
            Self::Bad => "BAD",
            Self::Busy => "BUSY",
            Self::NotReady => "NOT_READY",
            Self::TooFast => "TOO_FAST",
            Self::Resting => "RESTING",
            Self::Blocked => "BLOCKED",
            Self::Unsupported => "UNSUPPORTED",
            Self::Locked => "LOCKED",
        }
    }
}

impl Command {
    pub fn parse(line: &str) -> Result<Command, CommandError> {
        use CommandError::Bad;
        let line = line.trim();
        let (name, arg) = match line.split_once(':') {
            Some((n, a)) => (n, Some(a)),
            None => (line, None),
        };
        let slot = |a: &str| a.parse::<u8>().ok().filter(|n| (1..=3).contains(n)).ok_or(Bad);
        Ok(match (name, arg) {
            ("PING", None) => Command::Ping,
            ("GET_STATUS", None) => Command::GetStatus,
            ("START", None) => Command::Start,
            ("STOP", None) => Command::Stop,
            ("SET_AMP", Some(a)) => Command::SetAmp(parse_ma(a).ok_or(Bad)?),
            ("SET_MODE", Some(a)) => Command::SetMode(Mode::parse(a).ok_or(Bad)?),
            ("SET_WIDTH", Some(a)) => Command::SetWidth(in_range(a, MIN_WIDTH_US, MAX_WIDTH_US)?),
            ("SET_FREQ", Some(a)) => Command::SetFreq(in_range(a, MIN_HZ, MAX_HZ)?),
            ("SET_TIME", Some(a)) => {
                Command::SetTime(in_range(a, MIN_MINUTES as u16, MAX_MINUTES as u16)? as u8)
            }
            ("SET_SOUND", Some(a)) => {
                Command::SetSound(in_range(a, 0, 2).ok().and_then(|v| Volume::from_number(v as u8)).ok_or(Bad)?)
            }
            ("SET_LANG", Some("UK")) => Command::SetLang(Lang::Uk),
            ("SET_LANG", Some("EN")) => Command::SetLang(Lang::En),
            ("SET_SIZE", Some(a)) => Command::SetSize(a.parse().ok().and_then(Size::from_number).ok_or(Bad)?),
            ("SET_CARE", Some("0")) => Command::SetCare(None),
            ("SET_CARE", Some(a)) => Command::SetCare(Some(a.parse().ok().filter(|v| CARE_MA.contains(v)).ok_or(Bad)?)),
            ("SET_INNER", Some("0")) => Command::SetInner(false),
            ("SET_INNER", Some("1")) => Command::SetInner(true),
            ("SET_HIDDEN", Some("0")) => Command::SetHidden(false),
            ("SET_HIDDEN", Some("1")) => Command::SetHidden(true),
            ("LISTEN", None) => Command::Listen,
            ("SAVE_PROFILE", Some(a)) => Command::SaveProfile(slot(a)?),
            ("LOAD_PROFILE", Some(a)) => Command::LoadProfile(slot(a)?),
            ("SET_WAVE", _) => return Err(CommandError::Unsupported),
            _ => return Err(Bad),
        })
    }

    pub fn encode(&self) -> Line {
        let mut s = Line::new();
        // The longest command is far below the capacity of `Line`.
        let _ = match self {
            Command::Ping => write!(s, "PING"),
            Command::GetStatus => write!(s, "GET_STATUS"),
            Command::Start => write!(s, "START"),
            Command::Stop => write!(s, "STOP"),
            Command::SetAmp(ua) => write!(s, "SET_AMP:{}", Ma(*ua)),
            Command::SetMode(m) => write!(s, "SET_MODE:{}", m.code()),
            Command::SetWidth(v) => write!(s, "SET_WIDTH:{v}"),
            Command::SetFreq(v) => write!(s, "SET_FREQ:{v}"),
            Command::SetTime(v) => write!(s, "SET_TIME:{v}"),
            Command::SetSound(v) => write!(s, "SET_SOUND:{}", *v as u8),
            Command::SetLang(l) => write!(s, "SET_LANG:{}", l.code()),
            Command::SetSize(v) => write!(s, "SET_SIZE:{}", *v as u8),
            Command::SetCare(v) => write!(s, "SET_CARE:{}", v.unwrap_or(0)),
            Command::SetInner(v) => write!(s, "SET_INNER:{}", *v as u8),
            Command::SetHidden(v) => write!(s, "SET_HIDDEN:{}", *v as u8),
            Command::Listen => write!(s, "LISTEN"),
            Command::SaveProfile(n) => write!(s, "SAVE_PROFILE:{n}"),
            Command::LoadProfile(n) => write!(s, "LOAD_PROFILE:{n}"),
        };
        s
    }
}

fn in_range(a: &str, lo: u16, hi: u16) -> Result<u16, CommandError> {
    a.parse().ok().filter(|v| (lo..=hi).contains(v)).ok_or(CommandError::Bad)
}

/// "5", "5.5" → µA. At most one decimal; no signs, no exponents.
fn parse_ma(a: &str) -> Option<u32> {
    let (whole, tenth) = a.split_once('.').unwrap_or((a, "0"));
    let digits = |s: &str, max: usize| {
        (!s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<u32>().ok())
            .flatten()
    };
    let ua = digits(whole, 3)? * 1_000 + digits(tenth, 1)? * 100;
    (ua <= STRONG_MAX_UA).then_some(ua)
}

/// Prints µA as "5.5".
pub struct Ma(pub u32);
impl core::fmt::Display for Ma {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}", self.0 / 1_000, self.0 % 1_000 / 100)
    }
}

/// Everything the phone needs to draw its screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Status {
    pub state: State,
    pub why: Why,
    pub mode: Mode,
    pub amp_ua: u32,
    /// The level the person chose; above `amp_ua` while the skin is too dry.
    pub goal_ua: u32,
    pub max_ua: u32,
    pub width_us: u16,
    pub hz: u16,
    /// Resistance at the end of the first phase; `None` without a reading.
    pub z_ohm: Option<u32>,
    /// Resistance at its start, before the outer skin layer charges up.
    pub rs_ohm: Option<u32>,
    pub battery: u8,
    pub left_s: u16,
    pub minutes: u8,
    pub settled: bool,
    pub sound: Volume,
    pub lang: Lang,
    /// Between two contractions.
    pub rest: bool,
    pub size: Size,
    /// The lower ceiling for a delicate place, in mA.
    pub care: Option<u8>,
    /// The current goes through the load inside, not through a body.
    pub inner: bool,
    /// The program is a secret for now.
    pub hidden: bool,
    /// The board has an input for muscle signals.
    pub can_listen: bool,
    /// The switch of the output stage stands at 100 mA.
    pub strong: bool,
    /// Present while the device reads a muscle.
    pub muscle: Option<Reading>,
}

impl Status {
    pub fn encode(&self) -> Line {
        let mut s = Line::new();
        let _ = write!(
            s,
            "STATE:{};WHY:{};MODE:{};AMP:{};MAX:{};US:{};HZ:{};Z:{};RS:{};BATT:{};LEFT:{};MIN:{};SET:{};SND:{};LANG:{};REST:{};SIZE:{};INNER:{};HIDE:{};EAR:{};HI:{};GOAL:{};CARE:{}",
            self.state.code(), self.why.code(), self.mode.code(), Ma(self.amp_ua), Ma(self.max_ua),
            self.width_us, self.hz, self.z_ohm.unwrap_or(0), self.rs_ohm.unwrap_or(0), self.battery,
            self.left_s, self.minutes, self.settled as u8, self.sound as u8, self.lang.code(), self.rest as u8, self.size as u8, self.inner as u8, self.hidden as u8, self.can_listen as u8, self.strong as u8, Ma(self.goal_ua), self.care.unwrap_or(0),
        );
        if let Some(r) = self.muscle {
            let _ = write!(s, ";{}", encode_reading(&r));
        }
        s
    }

    /// `None` if any field is missing or malformed: a half-received status
    /// must never be shown as the truth.
    pub fn parse(line: &str) -> Option<Status> {
        let get = |key: &str| line.trim().split(';').find_map(|kv| kv.split_once(':').filter(|(k, _)| *k == key).map(|(_, v)| v));
        let ohm = |key| get(key)?.parse::<u32>().ok().map(|v| (v > 0).then_some(v));
        let flag = |key| match get(key)? { "0" => Some(false), "1" => Some(true), _ => None };
        Some(Status {
            state: State::parse(get("STATE")?)?,
            why: Why::parse(get("WHY")?)?,
            mode: Mode::parse(get("MODE")?)?,
            amp_ua: parse_ma(get("AMP")?)?,
            goal_ua: parse_ma(get("GOAL")?)?,
            max_ua: parse_ma(get("MAX")?)?,
            width_us: get("US")?.parse().ok()?,
            hz: get("HZ")?.parse().ok()?,
            z_ohm: ohm("Z")?,
            rs_ohm: ohm("RS")?,
            battery: get("BATT")?.parse().ok()?,
            left_s: get("LEFT")?.parse().ok()?,
            minutes: get("MIN")?.parse().ok()?,
            settled: flag("SET")?,
            sound: Volume::from_number(get("SND")?.parse().ok()?)?,
            lang: Lang::parse(get("LANG")?)?,
            rest: flag("REST")?,
            inner: flag("INNER")?,
            hidden: flag("HIDE")?,
            can_listen: flag("EAR")?,
            strong: flag("HI")?,
            muscle: match get("EMG") {
                Some(v) => Some(parse_reading(v)?),
                None => None,
            },
            care: match get("CARE")?.parse().ok()? {
                0 => None,
                v if CARE_MA.contains(&v) => Some(v),
                _ => return None,
            },
            size: Size::from_number(get("SIZE")?.parse().ok()?)?,
        })
    }
}

/// Sent on its own ten times a second, because a status is too long for that.
pub fn encode_reading(r: &Reading) -> String<32> {
    let mut s = String::new();
    let _ = write!(s, "EMG:{},{},{},{}", r.step as u8, r.uv, r.rest_uv, r.peak_uv);
    s
}

/// Reads what follows `EMG:`.
pub fn parse_reading(v: &str) -> Option<Reading> {
    let mut parts = v.trim().split(',').map(|p| p.parse::<u16>().ok());
    let mut next = || parts.next().flatten();
    let r = Reading { step: Step::from_number(u8::try_from(next()?).ok()?)?, uv: next()?, rest_uv: next()?, peak_uv: next()? };
    parts.next().is_none().then_some(r)
}

/// What the device answers to one line from the phone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    /// Pings are frequent and need no answer.
    Quiet,
    Done,
    /// A code is on the screen; this is the salt that goes with it.
    Salt(u32),
    Refused(CommandError),
}

impl Reply {
    /// Whether the line came from the phone that knows the code.
    pub const fn trusted(self) -> bool { !matches!(self, Reply::Salt(_) | Reply::Refused(CommandError::Locked)) }

    pub fn encode(self) -> Option<Line> {
        let mut s = Line::new();
        let _ = match self {
            Reply::Quiet => return None,
            Reply::Done => write!(s, "OK"),
            Reply::Salt(v) => write!(s, "CODE:{v:08x}"),
            Reply::Refused(e) => write!(s, "ERROR:{}", e.code()),
        };
        Some(s)
    }
}

/// Collects bytes into lines. Bluetooth delivers them in arbitrary pieces.
#[derive(Default)]
pub struct LineReader {
    buf: heapless::Vec<u8, LINE>,
    overflow: bool,
}

impl LineReader {
    pub const fn new() -> Self {
        LineReader { buf: heapless::Vec::new(), overflow: false }
    }

    /// Returns a line once its newline arrives. Over-long and non-UTF-8 lines
    /// are dropped whole, never truncated into a different command.
    pub fn push(&mut self, byte: u8) -> Option<Line> {
        if byte != b'\n' {
            if self.buf.push(byte).is_err() {
                self.overflow = true;
            }
            return None;
        }
        let ok = !core::mem::take(&mut self.overflow);
        let line = core::str::from_utf8(&self.buf).ok().map(str::trim).filter(|l| ok && !l.is_empty());
        let out = line.and_then(|l| Line::try_from(l).ok());
        self.buf.clear();
        out
    }
}
