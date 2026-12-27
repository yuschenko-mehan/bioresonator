//! Virtual skin: Rs in series with Rp ∥ C, slowly getting moister.
use crate::{engine::*, Board};

#[derive(Clone, Copy, Debug)]
pub struct Skin {
    /// 0 = lifted off, 1 = pressed firmly.
    pub contact: f32,
    /// 0 = very dry, 1 = moist. Rises by itself during a session.
    pub moisture: f32,
    /// Electrodes touching each other.
    pub touching: bool,
    /// Dries out slowly instead of getting moister.
    pub drying: bool,
    /// How many times larger the electrodes are than small ones of about 3 cm².
    pub area: f32,
    noise: u32,
}

impl Default for Skin {
    fn default() -> Self {
        Skin { contact: 0.8, moisture: 0.15, touching: false, drying: false, area: 1.0, noise: 0x02F6_E2B1 }
    }
}

/// Volts that reach the load, and what stands in series with it. For board 0.4
/// they were fitted to its simulation: 100 mA into 500 Ω, 62 into 1 kΩ, 33 into 2.
const fn supply(board: Board) -> (f32, f32) {
    match board {
        Board::V03 => (23.1, 680.0),
        Board::V04 => (70.5, 138.0),
    }
}

impl Skin {
    pub fn with(contact: f32, moisture: f32) -> Skin {
        Skin { contact, moisture, ..Skin::default() }
    }

    pub fn under(self, area: f32) -> Skin { Skin { area, ..self } }

    /// Moves `dt_s` seconds ahead, `ua` being the current now applied.
    pub fn advance(&mut self, dt_s: f32, ua: u32) {
        if self.drying {
            self.moisture = (self.moisture - 0.04 * dt_s).max(0.0);
            return;
        }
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
        (380.0 + 90.0 / press, (6_500.0 - 5_200.0 * self.moisture) / press.sqrt() / self.area, 35e-9 * press * self.area)
    }

    /// Runs one pulse through the output stage and the skin.
    pub fn pulse(&mut self, pulse: Pulse, board: Board, strong: bool) -> Sample {
        let (volts, series) = supply(board);
        if self.contact < 0.05 && !self.touching {
            return Sample { v_early_mv: (volts * 1e3) as u32, v_late_mv: (volts * 1e3) as u32, ..Sample::default() };
        }
        // The real DAC code, so that rounding in firmware shows up here too.
        let scale = board.scale(strong);
        let wanted = scale.dac_code(pulse.ua()) as f32 * 3.3 / 4095.0 / (scale.set_mohm as f32 / 1e3);
        let (rs, rp, c) = self.model();
        let z = |t_us: f32| rs + rp * (1.0 - (-t_us * 1e-6 / (rp * c)).exp());
        let early = 5.0;
        let late = pulse.width_us() as f32 - 5.0;
        let amps = |ohm: f32| wanted.min(volts / (series + ohm));
        let (i0, i1) = (amps(z(early)), amps(z(late)));
        // Phase two first has to undo the charge that phase one left on the
        // capacitor, so its last voltage is smaller.
        let grown = 1.0 - (-late * 1e-6 / (rp * c)).exp();
        let minus = rs + rp * grown * grown;
        let mean = (i0 + i1) / 2.0 * 1e6;
        Sample {
            i_plus_ua: (mean * self.jitter()) as u32,
            i_minus_ua: (mean * self.jitter()) as u32,
            v_early_mv: (i0 * z(early) * 1e3 * self.jitter()) as u32,
            v_late_mv: (i1 * z(late) * 1e3 * self.jitter()) as u32,
            v_minus_mv: (i1 * minus * 1e3 * self.jitter()) as u32,
        }
    }
}

/// A working muscle as the amplifier hears it: noise that grows with the
/// effort, mains hum, and a slow drift.
#[derive(Clone, Copy, Debug)]
pub struct Muscle {
    /// 0 = relaxed, 1 = as hard as this person can.
    pub effort: f32,
    pub loose: bool,
    noise: u32,
    clock: u32,
}

impl Default for Muscle {
    fn default() -> Self { Muscle { effort: 0.0, loose: false, noise: 0x6C07_8965, clock: 0 } }
}

impl Muscle {
    /// The next of [`crate::muscle::RATE_HZ`] samples a second, in µV.
    pub fn sample(&mut self) -> Option<f32> {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.clock += 1;
        let t = self.clock as f32 / crate::muscle::RATE_HZ as f32;
        let random = (self.noise >> 8) as f32 / (1 << 23) as f32 - 1.0;
        let wave = |hz: f32| (t % (10.0 / hz) * hz * core::f32::consts::TAU).sin();
        (!self.loose).then(|| random * (8.0 + 600.0 * self.effort) + 120.0 * wave(50.0) + 800.0 * wave(0.4))
    }
}

const fn full(board: Board) -> f32 {
    match board { Board::V03 => 24_000.0, Board::V04 => 70_000.0 }
}

/// The output stage with everything behind the engine's back: the supply, its
/// cut-off, the relay, and the faults a person may want to try.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub board: Board,
    /// The switch stands at 100 mA.
    pub strong: bool,
    pub rail_mv: f32,
    /// The cut-off ignores the missing signal.
    pub stuck: bool,
    /// One half of the bridge gives only part of the current.
    pub weak: bool,
    /// A switch is shorted: the reversed phase bypasses the load.
    pub shorted: bool,
}

impl Default for Stage {
    fn default() -> Self { Stage { board: Board::V03, strong: false, rail_mv: 24_000.0, stuck: false, weak: false, shorted: false } }
}

impl Stage {
    pub fn on(board: Board) -> Stage { Stage { board, rail_mv: full(board), ..Stage::default() } }

    pub fn sense(&self, usb: bool) -> Sense { Sense { rail_mv: self.rail_mv as u32, usb, strong: self.strong, ..Sense::GOOD } }

    pub fn advance(&mut self, dt_s: f32, fed: bool) {
        let to = if fed || self.stuck { full(self.board) } else { 0.0 };
        self.rail_mv += (to - self.rail_mv) * (dt_s / 0.05).min(1.0);
    }

    pub fn pulse(&self, pulse: Pulse, skin: &mut Skin, electrodes_on: bool) -> Sample {
        let mut s = if electrodes_on { skin.pulse(pulse, self.board, self.strong) } else {
            let i = pulse.ua();
            let v = (i as f32 / 1e6 * self.board.check_ohm() as f32 * 1e3) as u32; // volts to mV
            Sample { i_plus_ua: i, i_minus_ua: i, v_early_mv: v, v_late_mv: v, v_minus_mv: v }
        };
        if self.weak {
            s.i_minus_ua /= 2;
        }
        if self.shorted {
            s.v_minus_mv = 0;
        }
        s
    }
}
