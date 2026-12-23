//! The clicks and tones of the demo device, through Web Audio.
use bioreso_core::Sound;
use web_sys::{AudioContext, OscillatorType};

pub struct Speaker(AudioContext);

impl Speaker {
    /// Browsers allow this only inside a click.
    pub fn new() -> Option<Speaker> {
        let c = AudioContext::new().ok()?;
        let _ = c.resume();
        Some(Speaker(c))
    }

    /// `late_ms`: how far into this frame the sound belongs.
    pub fn play(&self, sound: Sound, late_ms: f64) {
        let (hz, ms, gain) = match sound {
            Sound::Click { volume } => (4_000.0, 1.5, 0.05 + volume as f32 / 300.0),
            Sound::Key => (3_000.0, 15.0, 0.08),
            Sound::Settled => (2_600.0, 400.0, 0.12),
            Sound::End => (1_800.0, 500.0, 0.12),
            Sound::Alarm => (3_600.0, 900.0, 0.12),
        };
        let _ = self.tone(hz, ms / 1e3, gain, late_ms / 1e3);
    }

    fn tone(&self, hz: f32, len: f64, gain: f32, late: f64) -> Result<(), wasm_bindgen::JsValue> {
        let (o, g) = (self.0.create_oscillator()?, self.0.create_gain()?);
        o.set_type(OscillatorType::Square);
        o.frequency().set_value(hz);
        g.gain().set_value(gain);
        o.connect_with_audio_node(&g)?;
        g.connect_with_audio_node(&self.0.destination())?;
        let at = self.0.current_time() + 0.02 + late;
        o.start_with_when(at)?;
        o.stop_with_when(at + len)
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.0.close();
    }
}
