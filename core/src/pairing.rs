//! Proof that a command comes from the phone of the person at the device.
//!
//! The JDY-23 lets any phone in range connect and has no password that would
//! stop it. So the device shows a six-digit code, the person types it into the
//! app, and from then on every command carries a tag that only a phone with
//! that code can compute. The code itself is never sent.
//!
//! What this does not stop: somebody who records the radio traffic can try all
//! million codes at home. A code therefore lasts only until the power is cut.
use crate::protocol::{CommandError, Line};
use core::fmt::Write;

pub const CODES: u32 = 1_000_000;
/// The code stays on the screen this long.
const OFFER_US: u64 = 90_000_000;
/// Wrong answers before the code is withdrawn...
const TRIES: u8 = 3;
/// ...and how long the next one has to wait.
const PAUSE_US: u64 = 60_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key(u64, u64);

impl Key {
    /// `nonce` comes from the phone and `salt` from the device, so that a
    /// recording of an earlier session is of no use.
    pub const fn new(code: u32, nonce: u32, salt: u32) -> Key {
        Key(code as u64 | (nonce as u64) << 32, salt as u64 | 0x6269_6F72 << 32)
    }

    fn tag(&self, signed: &str) -> u32 { siphash(self.0, self.1, signed.as_bytes()) as u32 }
}

/// The phone's side: numbers and signs the commands.
#[derive(Clone, Copy, Debug)]
pub struct Signer {
    key: Key,
    count: u32,
}

impl Signer {
    pub const fn new(key: Key) -> Signer { Signer { key, count: 0 } }

    /// `SET_AMP:5.5` becomes `SET_AMP:5.5#7#1a2b3c4d`.
    pub fn sign(&mut self, command: &str) -> Line {
        self.count += 1;
        let mut s = Line::new();
        // The longest command is far below the capacity of `Line`.
        let _ = write!(s, "{command}#{}", self.count);
        let tag = self.key.tag(&s);
        let _ = write!(s, "#{tag:08x}");
        s
    }
}

struct Offer {
    code: u32,
    key: Key,
    until_us: u64,
    wrong: u8,
}

/// The device's side.
#[derive(Default)]
pub struct Guard {
    /// The phone that knows the code, and the number of its last command.
    paired: Option<(Key, u32)>,
    /// A new code does not cancel the old phone until somebody types it in.
    offer: Option<Offer>,
    closed_until_us: u64,
}

impl Guard {
    /// The code to show, if a phone has asked for one.
    pub fn code(&self) -> Option<u32> { self.offer.as_ref().map(|o| o.code) }

    pub fn withdraw(&mut self) { self.offer = None; }

    pub fn tick(&mut self, now: u64) {
        if self.offer.as_ref().is_some_and(|o| now > o.until_us) {
            self.withdraw();
        }
    }

    /// Makes a new code and returns the salt to send. `random` must be
    /// unpredictable: whoever can guess it knows the code.
    pub fn offer(&mut self, nonce: u32, random: u64, now: u64) -> Result<u32, CommandError> {
        if now < self.closed_until_us {
            return Err(CommandError::TooFast);
        }
        let (code, salt) = ((random >> 32) as u32 % CODES, random as u32);
        // Asking again must not give a stranger more guesses.
        let wrong = self.offer.as_ref().map_or(0, |o| o.wrong);
        self.offer = Some(Offer { code, key: Key::new(code, nonce, salt), until_us: now + OFFER_US, wrong });
        Ok(salt)
    }

    /// The bare command, if the line was signed by the paired phone.
    pub fn check<'a>(&mut self, line: &'a str, now: u64) -> Result<&'a str, CommandError> {
        const LOCKED: CommandError = CommandError::Locked;
        let (signed, tag) = line.trim().rsplit_once('#').ok_or(LOCKED)?;
        let (command, count) = signed.rsplit_once('#').ok_or(LOCKED)?;
        let count: u32 = count.parse().map_err(|_| LOCKED)?;
        let tag = u32::from_str_radix(tag, 16).map_err(|_| LOCKED)?;
        if let Some((key, last)) = &mut self.paired {
            if key.tag(signed) == tag {
                // A repeated number is a recording of an earlier command.
                if count <= *last {
                    return Err(LOCKED);
                }
                *last = count;
                return Ok(command);
            }
        }
        if let Some(o) = &mut self.offer {
            if o.key.tag(signed) == tag {
                self.paired = Some((o.key, count));
                self.withdraw();
                return Ok(command);
            }
            o.wrong += 1;
            if o.wrong >= TRIES {
                self.withdraw();
                self.closed_until_us = now + PAUSE_US;
            }
        }
        Err(LOCKED)
    }
}

/// SipHash-2-4 by Aumasson and Bernstein.
fn siphash(k0: u64, k1: u64, data: &[u8]) -> u64 {
    fn rounds(v: &mut [u64; 4], n: usize) {
        for _ in 0..n {
            v[0] = v[0].wrapping_add(v[1]);
            v[1] = v[1].rotate_left(13) ^ v[0];
            v[0] = v[0].rotate_left(32);
            v[2] = v[2].wrapping_add(v[3]);
            v[3] = v[3].rotate_left(16) ^ v[2];
            v[0] = v[0].wrapping_add(v[3]);
            v[3] = v[3].rotate_left(21) ^ v[0];
            v[2] = v[2].wrapping_add(v[1]);
            v[1] = v[1].rotate_left(17) ^ v[2];
            v[2] = v[2].rotate_left(32);
        }
    }
    let mut v = [k0 ^ 0x736f_6d65_7073_6575, k1 ^ 0x646f_7261_6e64_6f6d, k0 ^ 0x6c79_6765_6e65_7261, k1 ^ 0x7465_6462_7974_6573];
    let word = |part: &[u8]| part.iter().rev().fold(0u64, |w, b| w << 8 | *b as u64);
    let mut absorb = |m: u64| {
        v[3] ^= m;
        rounds(&mut v, 2);
        v[0] ^= m;
    };
    let whole = data.chunks_exact(8);
    let rest = whole.remainder();
    whole.for_each(|c| absorb(word(c)));
    absorb((data.len() as u64) << 56 | word(rest));
    v[2] ^= 0xff;
    rounds(&mut v, 4);
    v[0] ^ v[1] ^ v[2] ^ v[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siphash_matches_the_published_vectors() {
        let k = |a: u8| u64::from_le_bytes(core::array::from_fn(|i| a + i as u8));
        let data: [u8; 15] = core::array::from_fn(|i| i as u8);
        // From the reference implementation, for keys 00..0f.
        assert_eq!(siphash(k(0), k(8), &[]), 0x726f_db47_dd0e_0e31);
        assert_eq!(siphash(k(0), k(8), &data), 0xa129_ca61_49be_45e5);
    }

    #[test]
    fn only_the_right_code_pairs() {
        let mut g = Guard::default();
        let salt = g.offer(7, 123_456 << 32 | 99, 0).unwrap();
        assert_eq!((g.code(), salt), (Some(123_456), 99));
        assert_eq!(g.check(&Signer::new(Key::new(123_457, 7, salt)).sign("PING"), 0), Err(CommandError::Locked));
        let mut phone = Signer::new(Key::new(123_456, 7, salt));
        let line = phone.sign("PING");
        assert_eq!(g.check(&line, 0), Ok("PING"));
        assert_eq!(g.code(), None);
        assert_eq!(g.check(&line, 0), Err(CommandError::Locked), "a recording must not work");
        let mut changed = phone.sign("SET_AMP:0.5");
        assert_eq!(g.check(&changed.replace("0.5", "9.5"), 0), Err(CommandError::Locked));
        changed = phone.sign("SET_AMP:0.5");
        assert_eq!(g.check(&changed, 0), Ok("SET_AMP:0.5"));
    }

    #[test]
    fn guessing_is_slow_and_does_not_unpair() {
        let mut g = Guard::default();
        let salt = g.offer(1, 5 << 32 | 6, 0).unwrap();
        let mut owner = Signer::new(Key::new(5, 1, salt));
        assert!(g.check(&owner.sign("PING"), 0).is_ok());
        let mut guesses = 0;
        let mut now = 1;
        while now < 600_000_000 {
            if let Ok(salt) = g.offer(1, 77 << 32, now) {
                guesses += g.code().is_some() as u32;
                let _ = g.check(&Signer::new(Key::new(76, 1, salt)).sign("START"), now);
            }
            now += 100_000;
        }
        assert!(guesses <= 33, "{guesses} guesses in ten minutes");
        assert!(g.check(&owner.sign("STOP"), now).is_ok());
    }
}
