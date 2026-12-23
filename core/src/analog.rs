//! Conversions for the board in "Карта пінів і BOM": 12 bits, 3.3 V reference.

const VREF_MV: u32 = 3_300;
const FULL: u32 = 4_095;
const SENSE_OHM: u32 = 22;

/// PA0, PA3, PC4: 100 kΩ / 13 kΩ divider.
pub const fn divider_24v_mv(counts: u16) -> u32 {
    counts as u32 * VREF_MV / FULL * 113 / 13
}

/// PA2: 100 kΩ / 100 kΩ divider.
pub const fn battery_mv(counts: u16) -> u32 {
    counts as u32 * VREF_MV * 2 / FULL
}

/// PA1: voltage on the 22 Ω sense resistor.
pub const fn sense_ua(counts: u16) -> u32 {
    (counts as u64 * VREF_MV as u64 * 1_000 / FULL as u64 / SENSE_OHM as u64) as u32
}

/// PA4: DAC through 40.2 kΩ / 10 kΩ, regulated across 22 Ω. Rounds down, so
/// the output is never above the request.
pub const fn dac_code(ua: u32) -> u16 {
    let ua = if ua > super::limits::MAX_UA { super::limits::MAX_UA } else { ua };
    // V_dac[µV] = I[µA] * 22 Ω * 50.2 / 10
    let uv = ua as u64 * SENSE_OHM as u64 * 502 / 100;
    let code = uv * FULL as u64 / (VREF_MV as u64 * 1_000);
    if code > FULL as u64 { FULL as u16 } else { code as u16 }
}
