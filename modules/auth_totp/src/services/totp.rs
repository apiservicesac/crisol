use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

// RFC 6238 over RFC 4226 HOTP.
pub struct Totp {
    key: Vec<u8>,
}

impl Totp {
    pub const DIGITS: u32 = 6;
    pub const TIMESTEP: i64 = 30;
    pub const WINDOW: i64 = 30;
    pub const ALGORITHM: &'static str = "SHA1";

    pub fn new(key: Vec<u8>) -> Self {
        Self { key }
    }

    pub fn hotp(&self, counter: u64) -> u32 {
        let Ok(mut mac) = Hmac::<Sha1>::new_from_slice(&self.key) else {
            return u32::MAX;
        };
        mac.update(&counter.to_be_bytes());
        let digest = mac.finalize().into_bytes();
        let offset = usize::from(digest[digest.len() - 1] & 0x0f);
        let truncated = u32::from_be_bytes([
            digest[offset],
            digest[offset + 1],
            digest[offset + 2],
            digest[offset + 3],
        ]) & 0x7fff_ffff;
        truncated % 10u32.pow(Self::DIGITS)
    }

    pub fn matches(&self, code: u32, now: i64, window: i64, timestep: i64) -> Option<u64> {
        let low = (now - window).div_euclid(timestep);
        let high = (now + window).div_euclid(timestep);
        (low..=high)
            .filter_map(|counter| u64::try_from(counter).ok())
            .find(|counter| self.hotp(*counter) == code)
    }

    pub fn code(&self, counter: u64) -> String {
        format!(
            "{:0width$}",
            self.hotp(counter),
            width = Self::DIGITS as usize
        )
    }
}
