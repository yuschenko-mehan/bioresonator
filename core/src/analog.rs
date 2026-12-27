//! Conversions between converter counts and real units: 12 bits, 3.3 V reference.
//! The numbers of each board are in [`crate::board`].

const VREF_MV: u32 = 3_300;
const FULL: u32 = 4_095;

/// How a board translates its voltages and its current.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Scale {
    /// Volts on an electrode per volt at the pin, as a fraction.
    pub electrode: (u32, u32),
    /// The same for the supply of the output stage.
    pub rail: (u32, u32),
    /// Millivolts at the ADC for each ampere of output.
    pub sense_mohm: u32,
    /// Millivolts from the DAC for each ampere of output.
    pub set_mohm: u32,
}

const fn times(counts: u16, (up, down): (u32, u32)) -> u32 {
    counts as u32 * VREF_MV / FULL * up / down
}

/// PA2: 100 kΩ / 100 kΩ divider, the same on every board.
pub const fn battery_mv(counts: u16) -> u32 {
    counts as u32 * VREF_MV * 2 / FULL
}

impl Scale {
    pub const fn electrode_mv(self, counts: u16) -> u32 { times(counts, self.electrode) }

    pub const fn rail_mv(self, counts: u16) -> u32 { times(counts, self.rail) }

    pub const fn sense_ua(self, counts: u16) -> u32 {
        (counts as u64 * VREF_MV as u64 * 1_000_000 / FULL as u64 / self.sense_mohm as u64) as u32
    }

    /// Rounds down, so the output is never above the request. A request above
    /// the full scale gives the full scale; limits are the caller's business.
    pub const fn dac_code(self, ua: u32) -> u16 {
        let code = ua as u64 * self.set_mohm as u64 * FULL as u64 / (VREF_MV as u64 * 1_000_000);
        if code > FULL as u64 { FULL as u16 } else { code as u16 }
    }
}

/// PB1 of board 0.4: rests at 1.82 V, 475 times the voltage on the skin.
/// `None` near either end, where a loose electrode or strong hum drives it.
pub fn muscle_uv(counts: f32) -> Option<f32> {
    let mv = counts * VREF_MV as f32 / FULL as f32;
    (150.0..=3_050.0).contains(&mv).then_some((mv - 1_820.0) * 1_000.0 / 475.0)
}
