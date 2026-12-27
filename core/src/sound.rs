//! What the piezo says. The melodies live here, so that the device and the
//! app sound the same.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    /// One per pulse, louder with more current.
    Click { volume: u8 },
    Key,
    /// Contact is good: the current may now be raised.
    Ready,
    /// A contraction is about to start.
    Cue,
    /// The contraction is over.
    Rest,
    Settled,
    LastMinute,
    BatteryLow,
    End,
    /// An electrode came off, or touches the other one.
    ContactLost,
    Alarm,
}

/// A tone, or silence where `hz` is 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub hz: u16,
    pub ms: u16,
}

const fn n(hz: u16, ms: u16) -> Note { Note { hz, ms } }

impl Sound {
    /// Everything but the click, for lists and tests.
    pub const SIGNALS: [Sound; 10] = [
        Sound::Ready, Sound::Cue, Sound::Rest, Sound::Settled, Sound::LastMinute,
        Sound::End, Sound::ContactLost, Sound::BatteryLow, Sound::Alarm, Sound::Key,
    ];

    pub const fn notes(self) -> &'static [Note] {
        match self {
            Sound::Click { .. } => const { &[n(4_000, 1)] },
            Sound::Key => const { &[n(3_000, 15)] },
            Sound::Ready => const { &[n(2_000, 80), n(0, 40), n(2_800, 120)] },
            Sound::Cue => const { &[n(2_400, 90), n(0, 60), n(2_400, 90), n(0, 60), n(3_200, 160)] },
            Sound::Rest => const { &[n(2_000, 140)] },
            Sound::Settled => const { &[n(2_600, 400)] },
            Sound::LastMinute => const { &[n(2_400, 100), n(0, 120), n(2_400, 100)] },
            Sound::BatteryLow => const { &[n(2_400, 150), n(0, 80), n(2_000, 150), n(0, 80), n(1_600, 250)] },
            Sound::End => const { &[n(2_400, 200), n(1_800, 400)] },
            Sound::ContactLost => const { &[n(3_600, 90), n(0, 70), n(3_600, 90), n(0, 70), n(3_600, 90)] },
            Sound::Alarm => const { &[n(3_600, 300), n(0, 100), n(3_600, 300), n(0, 100), n(3_600, 300)] },
        }
    }

    /// A sound never cuts off one of a higher rank.
    pub const fn rank(self) -> u8 {
        match self {
            Sound::Click { .. } => 0,
            Sound::Key => 1,
            Sound::ContactLost | Sound::Alarm => 3,
            _ => 2,
        }
    }
}

/// What the person wants to hear. Contact loss and faults always sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Volume {
    AlarmsOnly = 0,
    Everything = 1,
    NoClicks = 2,
}

impl Volume {
    /// From the most sound to the least.
    pub const ALL: [Volume; 3] = [Volume::Everything, Volume::NoClicks, Volume::AlarmsOnly];

    pub fn from_number(v: u8) -> Option<Volume> { Self::ALL.into_iter().find(|s| *s as u8 == v) }

    pub fn shifted(self, by: i8) -> Volume {
        let i = Self::ALL.iter().position(|v| *v == self).unwrap_or(0) as i32;
        Self::ALL[(i + by as i32).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    pub const fn allows(self, s: Sound) -> bool {
        let least = match self {
            Volume::Everything => 0,
            Volume::NoClicks => 1,
            Volume::AlarmsOnly => 3,
        };
        s.rank() >= least
    }
}
