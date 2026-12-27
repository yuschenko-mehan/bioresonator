//! How large the electrodes are, and how much current that size allows.
use crate::{board::Range, limits::*, Lang};

/// The smaller of the two counts. Ordered by area; the smallest comes first,
/// so a device that was never told assumes the most careful answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Size {
    #[default]
    Round10,
    Round20,
    Round32,
    Square40,
    Square50,
    Wide90,
}

impl Size {
    pub const ALL: [Size; 6] = [Size::Round10, Size::Round20, Size::Round32, Size::Square40, Size::Square50, Size::Wide90];

    pub fn from_number(n: u8) -> Option<Size> { Self::ALL.get(n as usize).copied() }

    pub fn shifted(self, by: i8) -> Size {
        Self::ALL[(self as i32 + by as i32).clamp(0, Self::ALL.len() as i32 - 1) as usize]
    }

    /// Area in mm², rounded down.
    pub const fn area_mm2(self) -> u32 {
        match self {
            Size::Round10 => 78,
            Size::Round20 => 314,
            Size::Round32 => 804,
            Size::Square40 => 1_600,
            Size::Square50 => 2_500,
            Size::Wide90 => 4_500,
        }
    }

    pub const fn name(self, l: Lang) -> &'static str {
        match self {
            Size::Round10 => l.pick("круглі 1 см", "round 1 cm"),
            Size::Round20 => l.pick("круглі 2 см", "round 2 cm"),
            Size::Round32 => l.pick("круглі 3,2 см", "round 3.2 cm"),
            Size::Square40 => l.pick("4 x 4 см", "4 x 4 cm"),
            Size::Square50 => l.pick("5 x 5 см", "5 x 5 cm"),
            Size::Wide90 => l.pick("5 x 9 см", "5 x 9 cm"),
        }
    }

    /// Highest current for this size at this phase width and rate, in whole
    /// steps. The r.m.s. of two equal phases is I · √(2 · width · rate).
    pub const fn ceiling_ua(self, width_us: u16, hz: u16, range: Range) -> u32 {
        // √(2wf) with w in µs is 1000 times too large; one more thousand keeps
        // three digits, and the extra 1 rounds the current down.
        let root = (2 * width_us as u64 * hz as u64 * 1_000_000).isqrt() + 1;
        let rms_ua = MAX_RMS_UA_PER_CM2 as u64 * self.area_mm2() as u64 / 100;
        let ua = rms_ua * 1_000_000 / root;
        let cap = range.ceiling_ua(width_us) as u64;
        (if ua < cap { ua } else { cap }) as u32 / STEP_UA * STEP_UA
    }
}
