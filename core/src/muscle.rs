//! Reading the electrical activity of a muscle while the output is off.
//!
//! Electrodes on skin pick up microvolts from a working muscle, together with
//! drift and mains hum. The filters below remove both; what is left is averaged
//! into one number that follows the effort. It has no meaning in newtons and
//! cannot be compared between people or placements, so every reading is shown
//! against the person's own rest and own strongest squeeze.

/// [`Meter::feed`] must be called this often.
pub const RATE_HZ: u32 = 1_000;
const SETTLE: u32 = 1_500;
const REST: u32 = 3_000;
const SQUEEZE: u32 = 4_000;
/// Averaging time of the envelope, in samples.
const SMOOTH: f32 = 150.0;
/// PRELIMINARY. A squeeze must stand out from rest at least this much, or a
/// percentage of it would only show noise.
const CLEAR_TIMES: f32 = 2.0;
const CLEAR_UV: f32 = 5.0;
/// Gone this long, the electrode is off, and the calibration is worth nothing.
/// Hum that clips now and then counts too: one lost sample weighs as much as
/// [`LOST`] good ones.
const LOOSE: u32 = 400;
const LOST: u32 = 4;
/// PRELIMINARY. More hum than this means that the reference electrode is off.
const HUM_UV: f32 = 1_000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Step {
    /// The filters forget what was there before.
    Settle = 0,
    Rest = 1,
    Squeeze = 2,
    Show = 3,
    /// The squeeze did not stand out from rest.
    Unclear = 4,
    Loose = 5,
}

impl Step {
    pub const ALL: [Step; 6] = [Step::Settle, Step::Rest, Step::Squeeze, Step::Show, Step::Unclear, Step::Loose];
    pub fn from_number(n: u8) -> Option<Step> { Self::ALL.get(n as usize).copied() }
}

/// What the screens show. Averages of the rectified signal, in µV.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reading {
    pub step: Step,
    pub uv: u16,
    pub rest_uv: u16,
    pub peak_uv: u16,
}

impl Reading {
    /// Effort against the person's own strongest squeeze, 0 to 100.
    pub fn percent(&self) -> Option<u8> {
        let span = self.peak_uv.checked_sub(self.rest_uv).filter(|s| *s > 0)?;
        (self.step == Step::Show).then(|| (self.uv.saturating_sub(self.rest_uv) as u32 * 100 / span as u32).min(100) as u8)
    }
}

/// Second-order filter, direct form II transposed.
#[derive(Clone, Copy)]
struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Filter {
    const fn new(b: [f32; 3], a: [f32; 2]) -> Filter { Filter { b, a, z: [0.0; 2] } }

    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

/// Coefficients for 1000 samples a second.
const FILTERS: [Filter; 3] = [
    // Butterworth high-pass, 20 Hz: drift and movement of the cables.
    Filter::new([0.914_969, -1.829_938, 0.914_969], [-1.822_695, 0.837_182]),
    // Notches with Q = 10 at 50 Hz and its strongest harmonic, 150 Hz.
    Filter::new([0.984_784, -1.873_171, 0.984_784], [-1.873_171, 0.969_568]),
    Filter::new([0.961_122, -1.129_867, 0.961_122], [-1.129_867, 0.922_244]),
];

pub struct Meter {
    filters: [Filter; 3],
    step: Step,
    count: u32,
    missing: u32,
    hum: f32,
    level: f32,
    rest: f32,
    peak: f32,
}

impl Default for Meter {
    fn default() -> Self { Meter::new() }
}

impl Meter {
    pub const fn new() -> Meter {
        Meter { filters: FILTERS, step: Step::Settle, count: 0, missing: 0, hum: 0.0, level: 0.0, rest: 0.0, peak: 0.0 }
    }

    fn go(&mut self, step: Step) { (self.step, self.count) = (step, 0); }

    /// The filters go on, so that hum which stays is still seen.
    fn off(&mut self) {
        *self = Meter { step: Step::Loose, missing: LOOSE, filters: self.filters, hum: self.hum, ..Meter::new() };
    }

    /// One sample in µV at the skin; `None` if the electrode is off or the
    /// amplifier has run into its limits.
    pub fn feed(&mut self, uv: Option<f32>) {
        let Some(uv) = uv else {
            self.missing += LOST;
            if self.missing >= LOOSE {
                self.off();
            }
            return;
        };
        self.missing = self.missing.saturating_sub(1);
        let [drift, hum, harmonic] = &mut self.filters;
        let steady = drift.run(uv);
        let quiet = hum.run(steady);
        let clean = harmonic.run(quiet);
        self.hum += ((steady - quiet).abs() - self.hum) / SMOOTH;
        if self.hum > HUM_UV {
            return self.off();
        }
        if self.step == Step::Loose {
            if self.missing > 0 {
                return;
            }
            self.go(Step::Settle);
        }
        self.level += (clean.abs() - self.level) / SMOOTH;
        self.count += 1;
        match self.step {
            Step::Settle if self.count >= SETTLE => self.go(Step::Rest),
            Step::Rest => {
                self.rest += self.level / REST as f32;
                if self.count >= REST {
                    self.go(Step::Squeeze);
                }
            }
            Step::Squeeze => {
                self.peak = self.peak.max(self.level);
                if self.count >= SQUEEZE {
                    self.go(if self.peak > self.rest * CLEAR_TIMES + CLEAR_UV { Step::Show } else { Step::Unclear });
                }
            }
            _ => {}
        }
    }

    pub fn reading(&self) -> Reading {
        Reading { step: self.step, uv: self.level as u16, rest_uv: self.rest as u16, peak_uv: self.peak as u16 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(hz: f32, uv: f32) -> f32 {
        let mut m = Meter::new();
        for i in 0..4_000 {
            m.feed(Some(1_000.0 + uv * (i as f32 * hz * core::f32::consts::TAU / RATE_HZ as f32).sin()));
        }
        m.level / uv
    }

    #[test]
    fn hum_and_drift_are_removed_and_muscle_is_kept() {
        for hz in [2.0, 50.0, 150.0] {
            assert!(level(hz, 500.0) < 0.02, "{hz} Hz: {}", level(hz, 500.0));
        }
        // A rectified sine averages 0.64 of its height.
        for hz in [80.0, 120.0, 250.0] {
            assert!((0.55..0.66).contains(&level(hz, 500.0)), "{hz} Hz: {}", level(hz, 500.0));
        }
    }

    fn session(rest: f32, squeeze: f32) -> Meter {
        let mut m = Meter::new();
        let mut i = 0;
        let mut run = |m: &mut Meter, uv: f32, n: u32| for _ in 0..n {
            i += 1;
            m.feed(Some(uv * (i as f32 * 0.7).sin()));
        };
        run(&mut m, rest, SETTLE + REST);
        assert_eq!(m.step, Step::Squeeze);
        run(&mut m, squeeze, SQUEEZE);
        run(&mut m, squeeze / 2.0, 1_500);
        m
    }

    #[test]
    fn effort_is_a_share_of_the_persons_own_squeeze() {
        let r = session(4.0, 400.0).reading();
        assert!((47..=52).contains(&r.percent().unwrap()), "{r:?}");
    }

    #[test]
    fn noise_is_not_turned_into_a_percentage() {
        let r = session(20.0, 25.0).reading();
        assert_eq!((r.step, r.percent()), (Step::Unclear, None));
    }

    #[test]
    fn a_loose_electrode_starts_everything_again() {
        let mut m = session(4.0, 400.0);
        (0..LOOSE).for_each(|_| m.feed(None));
        assert_eq!(m.reading().step, Step::Loose);
        (0..LOOSE).for_each(|_| m.feed(Some(0.0)));
        assert_eq!(m.reading(), Reading { step: Step::Settle, uv: 0, rest_uv: 0, peak_uv: 0 });
    }

    #[test]
    fn a_loose_reference_is_known_by_its_hum() {
        let hum = |m: &mut Meter, uv: f32| for i in 0..2_000 {
            m.feed(Some(uv * (i as f32 * 0.05 * core::f32::consts::TAU).sin()));
        };
        let mut m = Meter::new();
        hum(&mut m, 300.0);
        assert_ne!(m.reading().step, Step::Loose);
        hum(&mut m, 3_000.0);
        assert_eq!(m.reading().step, Step::Loose);
        hum(&mut m, 100.0);
        assert_ne!(m.reading().step, Step::Loose);
    }
}
