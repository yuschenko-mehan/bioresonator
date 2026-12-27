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
        let (gain, stretch) = match sound {
            // A single millisecond is too short for many phone speakers.
            Sound::Click { volume } => (0.05 + volume as f32 / 300.0, 1.5),
            Sound::Key => (0.08, 1.0),
            _ => (0.12, 1.0),
        };
        let mut at = late_ms / 1e3;
        for note in sound.notes() {
            let len = note.ms as f64 * stretch / 1e3;
            if note.hz > 0 {
                let _ = self.tone(note.hz as f32, len, gain, at);
            }
            at += len;
        }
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
