//! Virtual skin: Rs in series with Rp ∥ C, slowly getting moister.
use crate::{analog, engine::*, limits::GAP_US};

#[derive(Clone, Copy, Debug)]
pub struct Skin {
    /// 0 = lifted off, 1 = pressed firmly.
    pub contact: f32,
    /// 0 = very dry, 1 = moist. Rises by itself during a session.
    pub moisture: f32,
    /// Electrodes touching each other.
    pub touching: bool,
    noise: u32,
}

impl Default for Skin {
    fn default() -> Self {
        Skin { contact: 0.8, moisture: 0.15, touching: false, noise: 0x02F6_E2B1 }
    }
}

const SERIES_OHM: f32 = 680.0;
const RAIL_V: f32 = 24.0;
/// Saturated switches and the 22 Ω sense resistor.
const DROP_V: f32 = 0.9;

impl Skin {
    pub fn with(contact: f32, moisture: f32) -> Skin {
        Skin { contact, moisture, ..Skin::default() }
    }

    /// Moves `dt_s` seconds ahead, `ua` being the current now applied.
    pub fn advance(&mut self, dt_s: f32, ua: u32) {
        let pull = if ua > 0 { 0.030 } else { 0.004 };
        self.moisture += (0.7 - self.moisture).max(0.0) * pull * dt_s;
    }

    fn jitter(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        1.0 + ((self.noise % 1_000) as f32 / 1_000.0 - 0.5) * 0.02
    }

    /// (Rs, Rp in ohms, C in farads)
    pub fn model(&self) -> (f32, f32, f32) {
        if self.touching {
            return (20.0, 5.0, 1e-9);
        }
        let press = self.contact.clamp(0.0, 1.0).max(0.02);
        (380.0 + 90.0 / press, (6_500.0 - 5_200.0 * self.moisture) / press.sqrt(), 35e-9 * press)
    }

    /// Runs one pulse through the output stage and the skin.
    pub fn pulse(&mut self, pulse: Pulse) -> Sample {
        if self.contact < 0.05 && !self.touching {
            return Sample { v_early_mv: 23_000, v_late_mv: 23_000, ..Sample::default() };
        }
        // The real DAC code, so that rounding in firmware shows up here too.
        let wanted = analog::dac_code(pulse.ua()) as f32 * 3.3 / 4095.0 * 10.0 / 50.2 / 22.0;
        let (rs, rp, c) = self.model();
        let z = |t_us: f32| rs + rp * (1.0 - (-t_us * 1e-6 / (rp * c)).exp());
        let early = 5.0;
        let late = pulse.width_us() as f32 - 5.0;
        let amps = |ohm: f32| wanted.min((RAIL_V - DROP_V) / (SERIES_OHM + ohm));
        let (i0, i1) = (amps(z(early)), amps(z(late)));
        let _ = GAP_US; // the capacitor is assumed discharged by the mirror phase
        let mean = (i0 + i1) / 2.0 * 1e6;
        Sample {
            i_plus_ua: (mean * self.jitter()) as u32,
            i_minus_ua: (mean * self.jitter()) as u32,
            v_early_mv: (i0 * z(early) * 1e3 * self.jitter()) as u32,
            v_late_mv: (i1 * z(late) * 1e3 * self.jitter()) as u32,
        }
    }
}
