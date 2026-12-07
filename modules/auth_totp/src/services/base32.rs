/// RFC 4648 base32, how authenticator apps write TOTP secrets: encoded
/// without padding, decoded ignoring spaces, padding and case.
pub struct Base32;

impl Base32 {
    pub const ALPHABET: &'static [u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

    pub fn encode(bytes: &[u8]) -> String {
        let mut encoded = String::with_capacity(bytes.len().div_ceil(5) * 8);
        let mut buffer: u64 = 0;
        let mut bits = 0u32;
        for byte in bytes {
            buffer = (buffer << 8) | u64::from(*byte);
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                encoded.push(char::from(Self::ALPHABET[((buffer >> bits) & 31) as usize]));
            }
        }
        if bits > 0 {
            encoded.push(char::from(
                Self::ALPHABET[((buffer << (5 - bits)) & 31) as usize],
            ));
        }
        encoded
    }

    /// `None` when a character is not base32.
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        let mut decoded = Vec::with_capacity(text.len() * 5 / 8);
        let mut buffer: u64 = 0;
        let mut bits = 0u32;
        for character in text
            .chars()
            .filter(|character| !character.is_whitespace() && *character != '=')
        {
            let upper = character.to_ascii_uppercase();
            let value = Self::ALPHABET
                .iter()
                .position(|letter| char::from(*letter) == upper)?;
            buffer = (buffer << 5) | value as u64;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                decoded.push(((buffer >> bits) & 0xff) as u8);
            }
        }
        Some(decoded)
    }
}
