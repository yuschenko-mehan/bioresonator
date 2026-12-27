//! Stimulation programs.
//!
//! These presets are OURS. The names S1 and M1–M3 come from the spec, but the
//! PS 705 parameters behind them are unpublished, so nothing here claims to
//! reproduce them. E1–E5 and P1 follow timings from open papers; which paper,
//! and how far we differ from it, is in `docs/`.

/// The number is what gets stored in flash: never renumber, only append.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Mode {
    S1 = 0,
    M1 = 1,
    M2 = 2,
    M3 = 3,
    /// Single twitches, one a second.
    E1 = 4,
    /// Long work at a rate that nerves use themselves.
    E2 = 5,
    /// Strong contractions with a rest twice as long.
    E3 = 6,
    /// The 10 s on, 50 s off rhythm of Y. Kots, without the 2.5 kHz carrier.
    E4 = 7,
    /// A sound first, then the person contracts together with the current.
    E5 = 8,
    /// 2 and 100 Hz in turn, the "dense-disperse" wave of electroacupuncture.
    P1 = 9,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// Tingling: mostly the nerves of the skin.
    Points,
    /// Contractions: the motor nerves.
    Muscles,
}

/// What the program wants at one moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Beat {
    pub hz: u16,
    /// Share of the current chosen by the person, 0–100 %.
    pub envelope: u8,
}

/// Contraction and rest, over and over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Burst {
    pub on_ms: u32,
    pub off_ms: u32,
    /// Rise and fall, both inside `on_ms`.
    pub ramp_ms: u32,
}

/// How long before a contraction its sound comes.
pub const CUE_MS: u32 = 1_000;
/// Shorter rests have no room for a sound that would mean anything.
const CUE_NEEDS_MS: u32 = 5_000;

impl Burst {
    const fn at(self, t_ms: u32) -> u32 { t_ms % (self.on_ms + self.off_ms) }

    pub const fn envelope(self, t_ms: u32) -> u8 {
        let t = self.at(t_ms);
        let share = if t < self.ramp_ms {
            t * 100 / self.ramp_ms
        } else if t < self.on_ms - self.ramp_ms {
            100
        } else if t < self.on_ms {
            (self.on_ms - t) * 100 / self.ramp_ms
        } else {
            0
        };
        share as u8
    }

    pub const fn rests(self, t_ms: u32) -> bool { self.at(t_ms) >= self.on_ms }

    /// Fading or resting: a raise made now would be felt only in the next
    /// contraction, all at once.
    pub const fn hides_a_raise(self, t_ms: u32) -> bool { self.at(t_ms) >= self.on_ms - self.ramp_ms }

    pub const fn has_cue(self) -> bool { self.off_ms >= CUE_NEEDS_MS }

    /// The last moments of a rest that is long enough to deserve a warning.
    pub const fn cues(self, t_ms: u32) -> bool {
        self.has_cue() && self.at(t_ms) >= self.on_ms + self.off_ms - CUE_MS
    }
}

const SWEEP_MS: u32 = 4_000;
const SWEEP_LOW: u16 = 30;
const SWEEP_HIGH: u16 = 120;
const TURN_MS: u32 = 3_000;
const DISPERSE: u16 = 2;
const DENSE: u16 = 100;

impl Mode {
    /// In the order of the knob: one group after the other.
    pub const ALL: [Mode; 10] =
        [Mode::S1, Mode::M3, Mode::P1, Mode::M1, Mode::M2, Mode::E1, Mode::E2, Mode::E3, Mode::E4, Mode::E5];

    pub const fn code(self) -> &'static str {
        match self {
            Mode::S1 => "S1",
            Mode::M1 => "M1",
            Mode::M2 => "M2",
            Mode::M3 => "M3",
            Mode::E1 => "E1",
            Mode::E2 => "E2",
            Mode::E3 => "E3",
            Mode::E4 => "E4",
            Mode::E5 => "E5",
            Mode::P1 => "P1",
        }
    }

    pub const fn group(self) -> Group {
        match self {
            Mode::S1 | Mode::M3 | Mode::P1 => Group::Points,
            _ => Group::Muscles,
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        Self::ALL.into_iter().find(|m| m.code() == s)
    }

    pub fn stored(number: u8) -> Option<Mode> {
        Self::ALL.into_iter().find(|m| *m as u8 == number)
    }

    pub fn shifted(self, by: i8) -> Mode {
        let i = Self::ALL.iter().position(|m| *m == self).unwrap_or(0) as i32;
        Self::ALL[(i + by as i32).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    /// Default phase width and pulse rate.
    pub const fn preset(self) -> (u16, u16) {
        match self {
            Mode::S1 => (100, 80),
            Mode::M1 => (200, 10),
            Mode::M2 => (200, 40),
            Mode::M3 => (150, 75),
            Mode::E1 => (200, 1),
            Mode::E2 => (200, 20),
            Mode::E3 => (250, 50),
            Mode::E4 => (250, 50),
            Mode::E5 => (200, 30),
            Mode::P1 => (200, DISPERSE),
        }
    }

    pub const fn burst(self) -> Option<Burst> {
        let (on_ms, off_ms, ramp_ms) = match self {
            Mode::M2 => (4_000, 8_000, 1_000),
            Mode::E2 => (5_000, 2_000, 500),
            Mode::E3 => (10_000, 20_000, 2_000),
            Mode::E4 => (10_000, 50_000, 1_000),
            Mode::E5 => (6_000, 12_000, 1_500),
            _ => return None,
        };
        Some(Burst { on_ms, off_ms, ramp_ms })
    }

    /// These set their own rate, so a rate setting would be a lie there.
    pub const fn rate_is_fixed(self) -> bool {
        matches!(self, Mode::M3 | Mode::E1 | Mode::P1)
    }

    /// Lowest and highest rate the program will use.
    pub const fn rates(self, hz: u16) -> (u16, u16) {
        match self {
            Mode::M3 => (SWEEP_LOW, SWEEP_HIGH),
            Mode::P1 => (DISPERSE, DENSE),
            Mode::E1 => (1, 1),
            _ => (hz, hz),
        }
    }

    pub fn beat(self, hz: u16, t_ms: u32) -> Beat {
        let hz = match self {
            Mode::M3 => {
                let t = t_ms % (2 * SWEEP_MS);
                let up = if t < SWEEP_MS { t } else { 2 * SWEEP_MS - t };
                SWEEP_LOW + ((SWEEP_HIGH - SWEEP_LOW) as u32 * up / SWEEP_MS) as u16
            }
            Mode::P1 => if (t_ms / TURN_MS).is_multiple_of(2) { DISPERSE } else { DENSE },
            Mode::E1 => 1,
            _ => hz,
        };
        Beat { hz, envelope: self.burst().map_or(100, |b| b.envelope(t_ms)) }
    }
}
