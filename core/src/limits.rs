//! Hard limits. Nothing else in the project may define a larger number.
//!
//! The thresholds marked PRELIMINARY are engineering guesses. They must be
//! calibrated on resistors before the device touches a person.

/// Ceiling for everything but the strong range below.
pub const MAX_UA: u32 = 30_000;
/// Largest charge in one phase: 30 mA for 100 µs, the corner of the spec.
pub const MAX_PHASE_NC: u32 = 3_000;
/// The strong range of board 0.4, for muscle programs. Hardware stops the
/// output above 120 mA by itself. Commercial stimulators give 100 mA or more.
pub const STRONG_MAX_UA: u32 = 100_000;
/// 100 mA for the longest phase, 300 µs.
pub const STRONG_PHASE_NC: u32 = 30_000;
pub const STRONG_MAX_HZ: u16 = 100;
/// Largest r.m.s. current for each cm² of the smaller electrode. IEC 60601-2-10
/// asks for special attention above 2 mA/cm²; this device does not go there.
pub const MAX_RMS_UA_PER_CM2: u32 = 2_000;
/// Lower ceilings, in whole mA, that the phone may ask for over places where a
/// mistake costs more: the back of the chest, the abdomen, the groin. They can
/// only take current away. The numbers are our own caution, not a standard.
pub const CARE_MA: [u8; 2] = [5, 10];
/// One encoder click, and the largest raise a single phone command may ask for.
pub const STEP_UA: u32 = 500;
/// Shortest pause between two raises coming from the phone.
pub const REMOTE_RAISE_GAP_US: u64 = 250_000;

/// Shorter phases leave no time to measure, and at 30 mA are hardly felt.
pub const MIN_WIDTH_US: u16 = 50;
pub const MAX_WIDTH_US: u16 = 300;
/// Both switches are off between the phases, so the bridge cannot shoot through.
pub const GAP_US: u16 = 10;
/// Lowest and highest rate a person may set. Some programs go slower by
/// themselves, down to one pulse a second: see [`SLOW_HZ`].
pub const MIN_HZ: u16 = 10;
pub const MAX_HZ: u16 = 150;
pub const MIN_MINUTES: u8 = 1;
pub const MAX_MINUTES: u8 = 20;

/// Test pulse used to look for contact.
pub const PROBE_UA: u32 = 1_000;
pub const PROBE_WIDTH_US: u16 = 100;
pub const PROBE_HZ: u16 = 10;
/// Below this rate test pulses fill the gaps between the real ones, so that a
/// lifted electrode is noticed just as fast as at 10 Hz.
pub const SLOW_HZ: u16 = PROBE_HZ;
pub const SLOWEST_HZ: u16 = 1;

/// PRELIMINARY. Above this there is no usable contact.
pub const OPEN_OHM: u32 = 15_000;
/// PRELIMINARY. Contact quality, 0 to 4 bars. Dry or lightly touched skin has
/// a high resistance, and current then crowds into small spots and stings.
pub const fn contact_bars(z_ohm: u32) -> u8 {
    match z_ohm {
        0..=2_999 => 4,
        3_000..=5_999 => 3,
        6_000..=9_999 => 2,
        10_000..=OPEN_OHM => 1,
        _ => 0,
    }
}
/// PRELIMINARY. Below this the electrodes touch each other.
pub const SHORT_OHM: u32 = 150;
/// PRELIMINARY. A jump this large against the running average is "abrupt".
pub const JUMP_PERCENT: u32 = 35;
/// PRELIMINARY. Drift under this over [`SETTLE_WINDOW_S`] counts as settled...
pub const SETTLE_PERCENT: u32 = 2;
/// ...if the resistance has first moved at least this much.
pub const SETTLE_MIN_CHANGE_PERCENT: u32 = 5;
pub const SETTLE_WINDOW_S: usize = 20;

/// Only after a pulse of [`PROBE_UA`] has read the inner load: on a board without
/// the relay the electrodes are always connected, and must not get this.
pub const CHECK_UA: u32 = 5_000;
/// The strong range is also checked higher up, but only after the pulses
/// before have shown a plain resistor: skin would betray its capacitance.
pub const CHECK_STRONG_UA: [u32; 2] = [30_000, STRONG_MAX_UA];
/// PRELIMINARY. Rise during a phase that a resistor may show.
pub const CHECK_FLAT_PERCENT: u32 = 5;
pub const CHECK_FLAT_FLOOR_MV: u32 = 80;
pub const CHECK_HZ: u16 = 50;
pub const CHECK_PULSES: u8 = 5;
pub const CHECK_PERCENT: u32 = 10;
/// Noise of the voltage dividers, for the comparison above.
pub const CHECK_FLOOR_MV: u32 = 150;
/// PRELIMINARY. Starved of its signal, the cut-off must bring the supply below this...
pub const RAIL_OFF_MV: u32 = 10_000;
/// ...and back up, within this time each.
pub const CUTOFF_TIMEOUT_US: u64 = 2_000_000;
/// The relay between the output stage and the electrodes moves this long.
pub const RELAY_US: u64 = 20_000;

/// During a session the output goes back to the inner load this often for one
/// pulse. Readings on skin cannot tell every broken switch from dry skin.
pub const RECHECK_US: u64 = 60_000_000;
/// A program with rests is checked in a rest, but never later than this.
pub const RECHECK_WAITS_US: u64 = 30_000_000;

/// Good probe pulses in a row before the output is released.
pub const PROBES_NEEDED: u8 = 8;
pub const PROBE_TIMEOUT_US: u64 = 15_000_000;
/// The person has this long to confirm, on the device, a start sent by phone.
pub const CONFIRM_TIMEOUT_US: u64 = 15_000_000;
/// A phone that has taken control must be heard from at least this often.
pub const LINK_TIMEOUT_US: u64 = 3_000_000;

/// Reading a muscle ends by itself, to spare the battery.
pub const LISTEN_TIMEOUT_US: u64 = 600_000_000;

/// Phase charges may differ by this much before the output is latched off.
pub const IMBALANCE_PERCENT: u32 = 10;
/// More current than asked for by a quarter plus 1 mA, but never by more than
/// this, means that the regulator has failed.
pub const EXCESS_MAX_UA: u32 = 8_500;
/// ADC noise floor for the comparison above.
pub const IMBALANCE_FLOOR_UA: u32 = 300;
/// How far the real current may fall short of the setting before the setting
/// is lowered to match.
pub const SHORTFALL_PERCENT: u32 = 15;
pub const SHORTFALL_FLOOR_UA: u32 = 300;
/// The current really flows if no more than this is missing.
pub const REACHED_PERCENT: u32 = 5;
/// After the skin has taken current away, it comes back by one `STEP_UA` at a
/// time, never beyond what the person chose and has already felt.
pub const RETURN_CALM_US: u64 = 5_000_000;
pub const RETURN_STEP_US: u64 = 2_000_000;
pub const BAD_PULSES: u8 = 3;

pub const BATT_EMPTY_MV: u32 = 3_200;
/// PRELIMINARY. One warning sound before the battery is really empty.
pub const BATT_LOW_MV: u32 = 3_400;
pub const BATT_FULL_MV: u32 = 4_150;

/// Highest current allowed for a phase of this length, outside the strong range.
pub const fn ceiling_ua(width_us: u16) -> u32 { crate::board::SENSORY.ceiling_ua(width_us) }
