//! Settings in the last flash page, as a list of 32-byte records.
//!
//! Erasing a page stalls the processor for about 22 ms, longer than the
//! watchdog allows, so records are only appended while running. The page is
//! erased at boot, before the watchdog starts, once it is nearly full.
use bioreso_core::Settings;
use embassy_stm32::{
    flash::{Blocking, Flash},
    peripherals::FLASH,
    Peri,
};

const PAGE: u32 = 126 * 1024;
const PAGE_SIZE: u32 = 2 * 1024;
const RECORD: u32 = Settings::BYTES as u32;
const SLOTS: u32 = PAGE_SIZE / RECORD;
/// Room that must be free at boot.
const SPARE: u32 = 24;

pub struct Storage {
    flash: Flash<'static, Blocking>,
    next: u32,
}

impl Storage {
    /// Call before the watchdog is started.
    pub fn open(flash: Peri<'static, FLASH>) -> (Storage, Settings) {
        let mut s = Storage { flash: Flash::new_blocking(flash), next: 0 };
        let mut found = None;
        for slot in 0..SLOTS {
            let mut b = [0u8; Settings::BYTES];
            if s.flash.blocking_read(PAGE + slot * RECORD, &mut b).is_err() || b == [0xFF; Settings::BYTES] {
                break;
            }
            s.next = slot + 1;
            found = Settings::unpack(&b).or(found);
        }
        let settings = found.unwrap_or_default();
        if SLOTS - s.next < SPARE && s.flash.blocking_erase(PAGE, PAGE + PAGE_SIZE).is_ok() {
            s.next = 0;
            s.save(&settings);
        }
        (s, settings)
    }

    /// Each double word stalls the processor for about 0.1 ms.
    /// A full page silently keeps the older settings until the next boot.
    pub fn save(&mut self, settings: &Settings) {
        if self.next < SLOTS {
            let at = PAGE + self.next * RECORD;
            self.next += 1;
            for (i, word) in settings.pack().chunks(8).enumerate() {
                if self.flash.blocking_write(at + i as u32 * 8, word).is_err() {
                    return;
                }
            }
        }
    }
}
