//! Session log on the SD card: S0001.CSV, S0002.CSV, ... one row per second.
//! A missing or failing card never disturbs the session.
use crate::board;
use bioreso_core::{State, Status};
use core::fmt::Write;
use embassy_stm32::{
    gpio::{Level, Output, Speed},
    mode::Blocking,
    spi::{self, mode::Master, Spi},
    time::mhz,
};
use embassy_time::Delay;
use embedded_hal_bus::spi::ExclusiveDevice;
use embedded_sdmmc::{sdcard::spi::AcquireOpts, Mode, RawFile, RawVolume, SdCard, TimeSource, Timestamp, VolumeIdx, VolumeManager};
use heapless::String;

/// The board has no clock, so files carry a fixed date.
pub struct NoClock;
impl TimeSource for NoClock {
    fn get_timestamp(&self) -> Timestamp {
        Timestamp { year_since_1970: 56, zero_indexed_month: 0, zero_indexed_day: 0, hours: 0, minutes: 0, seconds: 0 }
    }
}

type Bus = ExclusiveDevice<Spi<'static, Blocking, Master>, Output<'static>, Delay>;
type Volumes = VolumeManager<SdCard<Bus, Delay>, NoClock, 2, 1, 1>;

pub struct Journal {
    volumes: Volumes,
    file: Option<(RawVolume, RawFile)>,
    second: Option<u32>,
    rows: u32,
    on: bool,
}

impl Journal {
    pub fn new(p: board::Card) -> Option<Journal> {
        let mut config = spi::Config::default();
        config.frequency = mhz(4);
        let bus = Spi::new_blocking(p.spi, p.sck, p.mosi, p.miso, config);
        let bus = ExclusiveDevice::new(bus, Output::new(p.cs, Level::High, Speed::VeryHigh), Delay).ok()?;
        // The default of 50 retries would hold the main thread for over 16 s
        // when there is no card, and the watchdog would restart the device.
        let options = AcquireOpts { use_crc: true, acquire_retries: 2 };
        let volumes = VolumeManager::new_with_limits(SdCard::new_with_options(bus, Delay, options), NoClock, 100);
        Some(Journal { volumes, file: None, second: None, rows: 0, on: false })
    }

    pub fn record(&mut self, s: &Status, now_s: u32) {
        let on = matches!(s.state, State::Probing | State::Running);
        if on && !self.on {
            self.file = self.create();
            self.rows = 0;
        }
        self.on = on;
        if self.second == Some(now_s) && on {
            return;
        }
        self.second = Some(now_s);
        let Some((volume, file)) = self.file else { return };
        let mut row = String::<96>::new();
        let _ = write!(
            row, "{},{},{},{},{},{},{},{},{}\n",
            self.rows, s.state.code(), s.why.code(), s.mode.code(), s.amp_ua, s.width_us,
            s.z_ohm.unwrap_or(0), s.rs_ohm.unwrap_or(0), s.settled as u8,
        );
        self.rows += 1;
        let mut ok = self.volumes.write(file, row.as_bytes()).is_ok();
        if self.rows % 10 == 0 {
            ok &= self.volumes.flush_file(file).is_ok();
        }
        if !on || !ok {
            let _ = self.volumes.close_file(file);
            let _ = self.volumes.close_volume(volume);
            self.file = None;
        }
    }

    fn create(&mut self) -> Option<(RawVolume, RawFile)> {
        // The card may have been swapped since the last session.
        self.volumes.device(|card| card.mark_card_uninit());
        let volume = self.volumes.open_raw_volume(VolumeIdx(0)).ok()?;
        let file = self.volumes.open_root_dir(volume).ok().and_then(|root| {
            let file = (1..=9_999u32).find_map(|n| {
                let mut name = String::<12>::new();
                write!(name, "S{n:04}.CSV").ok()?;
                match self.volumes.find_directory_entry(root, name.as_str()) {
                    Ok(_) => None,
                    Err(embedded_sdmmc::Error::NotFound) => {
                        Some(self.volumes.open_file_in_dir(root, name.as_str(), Mode::ReadWriteCreate).ok())
                    }
                    Err(_) => Some(None),
                }
            });
            let _ = self.volumes.close_dir(root);
            file.flatten()
        });
        match file {
            Some(f) => {
                let head = b"second,state,why,mode,current_ua,width_us,z_ohm,rs_ohm,settled\n";
                let _ = self.volumes.write(f, head);
                Some((volume, f))
            }
            None => {
                let _ = self.volumes.close_volume(volume);
                None
            }
        }
    }
}
