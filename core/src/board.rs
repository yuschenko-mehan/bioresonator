//! What differs between the two versions of the circuit board.
//!
//! Board 0.3 gives up to 30 mA from 24 V. Board 0.4 adds a range of 100 mA from
//! 70 V, chosen by a switch that the firmware can only read, and an amplifier
//! for muscle signals. Its numbers come from simulation, not from a bench.
use crate::{analog::Scale, limits::*, Group};
use core::ops::RangeInclusive;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Board {
    #[default]
    V03,
    V04,
}

/// How much one kind of program may give.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Range {
    pub max_ua: u32,
    pub phase_nc: u32,
}

/// Enough to feel. Points and complaints never get more, on either board.
pub const SENSORY: Range = Range { max_ua: MAX_UA, phase_nc: MAX_PHASE_NC };
/// Enough to contract a large muscle. Muscle programs on board 0.4 only.
pub const STRONG: Range = Range { max_ua: STRONG_MAX_UA, phase_nc: STRONG_PHASE_NC };

impl Range {
    /// Highest current allowed for a phase of this length.
    pub const fn ceiling_ua(self, width_us: u16) -> u32 {
        let w = if width_us == 0 { 1 } else { width_us as u32 };
        // nC * 1000 / µs = µA; rounded down to a whole step.
        let by_charge = self.phase_nc * 1_000 / w / STEP_UA * STEP_UA;
        if by_charge < self.max_ua { by_charge } else { self.max_ua }
    }
}

impl Board {
    /// `strong` is the position of the switch, and only board 0.4 has one.
    pub const fn scale(self, strong: bool) -> Scale {
        match (self, strong) {
            (Board::V03, _) => Scale { electrode: (113, 13), rail: (113, 13), sense_mohm: 22_000, set_mohm: 110_440 },
            (Board::V04, false) => Scale { electrode: (28, 1), rail: (40, 1), sense_mohm: 88_352, set_mohm: 88_352 },
            (Board::V04, true) => Scale { electrode: (28, 1), rail: (40, 1), sense_mohm: 28_112, set_mohm: 28_112 },
        }
    }

    /// The range for a program, given the switch and whether the strong range
    /// has been released for this build.
    pub fn range(self, strong: bool, group: Group, hz: u16) -> Range {
        if self == Board::V04 && strong && group == Group::Muscles && hz <= STRONG_MAX_HZ { STRONG } else { SENSORY }
    }

    pub const fn rail_mv(self) -> RangeInclusive<u32> {
        match self { Board::V03 => 20_000..=27_000, Board::V04 => 60_000..=76_000 }
    }

    /// The load inside the device that the self-check drives, 1 %.
    pub const fn check_ohm(self) -> u32 {
        match self { Board::V03 => 1_000, Board::V04 => 470 }
    }

    /// Both switches are off between the phases, so the bridge cannot shoot through.
    pub const fn gap_us(self) -> u16 {
        match self { Board::V03 => GAP_US, Board::V04 => 20 }
    }

    pub const fn has_muscle_input(self) -> bool { matches!(self, Board::V04) }
}
