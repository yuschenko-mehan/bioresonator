//! Stimulation programs.
//!
//! These presets are OURS. The names S1 and M1–M3 come from the spec, but the
//! PS 705 parameters behind them are unpublished, so nothing here claims to
//! reproduce them.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    S1,
    M1,
    M2,
    M3,
}

/// What the program wants at one moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Beat {
    pub hz: u16,
    /// Share of the current chosen by the person, 0–100 %.
    pub envelope: u8,
}

const BURST_ON_MS: u32 = 4_000;
const BURST_OFF_MS: u32 = 8_000;
const BURST_RAMP_MS: u32 = 1_000;
const SWEEP_MS: u32 = 4_000;
const SWEEP_LOW: u32 = 30;
const SWEEP_HIGH: u32 = 120;

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::S1, Mode::M1, Mode::M2, Mode::M3];

    pub const fn code(self) -> &'static str {
        match self {
            Mode::S1 => "S1",
            Mode::M1 => "M1",
            Mode::M2 => "M2",
            Mode::M3 => "M3",
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        Self::ALL.into_iter().find(|m| m.code() == s)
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
        }
    }

    /// M3 sweeps its own rate, so a rate setting would be a lie there.
    pub const fn rate_is_fixed(self) -> bool {
        matches!(self, Mode::M3)
    }

    pub fn beat(self, hz: u16, t_ms: u32) -> Beat {
        match self {
            Mode::S1 | Mode::M1 => Beat { hz, envelope: 100 },
            Mode::M2 => {
                let t = t_ms % (BURST_ON_MS + BURST_OFF_MS);
                let envelope = if t < BURST_RAMP_MS {
                    t * 100 / BURST_RAMP_MS
                } else if t < BURST_ON_MS - BURST_RAMP_MS {
                    100
                } else if t < BURST_ON_MS {
                    (BURST_ON_MS - t) * 100 / BURST_RAMP_MS
                } else {
                    0
                };
                Beat { hz, envelope: envelope as u8 }
            }
            Mode::M3 => {
                let t = t_ms % (2 * SWEEP_MS);
                let up = if t < SWEEP_MS { t } else { 2 * SWEEP_MS - t };
                let hz = SWEEP_LOW + (SWEEP_HIGH - SWEEP_LOW) * up / SWEEP_MS;
                Beat { hz: hz as u16, envelope: 100 }
            }
        }
    }
}
