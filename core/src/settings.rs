//! What survives a power cycle, packed into one 32-byte flash record.
use crate::{limits::*, Lang, Mode, Size, Volume};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    pub mode: Mode,
    pub width_us: u16,
    pub hz: u16,
    pub minutes: u8,
}

impl Profile {
    pub const fn preset(mode: Mode) -> Profile {
        let (width_us, hz) = mode.preset();
        Profile { mode, width_us, hz, minutes: 10 }
    }

    pub fn is_valid(&self) -> bool {
        (MIN_WIDTH_US..=MAX_WIDTH_US).contains(&self.width_us)
            && (if self.mode.rate_is_fixed() { SLOWEST_HZ } else { MIN_HZ }..=MAX_HZ).contains(&self.hz)
            && (MIN_MINUTES..=MAX_MINUTES).contains(&self.minutes)
    }

    fn pack(&self) -> [u8; 6] {
        let (w, h) = (self.width_us.to_le_bytes(), self.hz.to_le_bytes());
        [self.mode as u8, w[0], w[1], h[0], h[1], self.minutes]
    }

    fn unpack(b: &[u8]) -> Option<Profile> {
        let p = Profile {
            mode: Mode::stored(b[0])?,
            width_us: u16::from_le_bytes([b[1], b[2]]),
            hz: u16::from_le_bytes([b[3], b[4]]),
            minutes: b[5],
        };
        p.is_valid().then_some(p)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub lang: Lang,
    pub sound: Volume,
    pub now: Profile,
    pub slots: [Profile; 3],
    /// Shown as a reminder only. Every session still starts from zero.
    pub last_ua: u16,
    pub size: Size,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::Uk,
            sound: Volume::Everything,
            now: Profile::preset(Mode::S1),
            slots: [Profile::preset(Mode::S1), Profile::preset(Mode::M1), Profile::preset(Mode::M2)],
            last_ua: 0,
            size: Size::default(),
        }
    }
}

const MAGIC: u8 = 0xB1;

impl Settings {
    pub const BYTES: usize = 32;

    /// Highest current with these electrodes, this width and the fastest
    /// moment of this program.
    pub const fn ceiling_ua(&self) -> u32 {
        self.size.ceiling_ua(self.now.width_us, self.now.mode.rates(self.now.hz).1)
    }

    pub fn pack(&self) -> [u8; Self::BYTES] {
        let mut b = [0u8; Self::BYTES];
        b[0] = MAGIC;
        b[1] = self.lang as u8 | (self.sound as u8) << 1;
        b[2..4].copy_from_slice(&self.last_ua.to_le_bytes());
        b[4..10].copy_from_slice(&self.now.pack());
        for (i, s) in self.slots.iter().enumerate() {
            b[10 + i * 6..16 + i * 6].copy_from_slice(&s.pack());
        }
        b[28] = self.size as u8;
        let crc = crc16(&b[..30]);
        b[30..].copy_from_slice(&crc.to_le_bytes());
        b
    }

    /// `None` for blank, torn or out-of-range records.
    pub fn unpack(b: &[u8; Self::BYTES]) -> Option<Settings> {
        if b[0] != MAGIC || crc16(&b[..30]) != u16::from_le_bytes([b[30], b[31]]) {
            return None;
        }
        let last_ua = u16::from_le_bytes([b[2], b[3]]);
        Some(Settings {
            lang: if b[1] & 1 == 0 { Lang::Uk } else { Lang::En },
            sound: Volume::from_number(b[1] >> 1)?,
            now: Profile::unpack(&b[4..10])?,
            slots: [
                Profile::unpack(&b[10..16])?,
                Profile::unpack(&b[16..22])?,
                Profile::unpack(&b[22..28])?,
            ],
            last_ua: (last_ua as u32 <= MAX_UA).then_some(last_ua)?,
            // Zero in records of older firmware: the smallest, so the most careful.
            size: Size::from_number(b[28])?,
        })
    }
}

/// CRC-16/CCITT-FALSE.
fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |crc, b| {
        (0..8).fold(crc ^ (*b as u16) << 8, |c, _| if c & 0x8000 != 0 { c << 1 ^ 0x1021 } else { c << 1 })
    })
}
