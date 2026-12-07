use sha2::{Digest, Sha256};

/// The reference of a stored content: its SHA-256 as 64 lowercase hex digits.
pub struct ContentHash;

impl ContentHash {
    pub const LENGTH: usize = 64;

    pub fn of(content: &[u8]) -> String {
        Sha256::digest(content)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// Whether the text has the shape of a reference (it is safe as a file name).
    pub fn is_valid(reference: &str) -> bool {
        reference.len() == Self::LENGTH
            && reference
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }
}
