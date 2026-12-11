use sha2::{Digest, Sha256};

use crate::SecurityError;

// Only the SHA-256 is stored, so a leaked table cannot open sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionToken {
    value: String,
}

impl SessionToken {
    pub const BYTES: usize = 32;

    pub fn generate() -> Result<Self, SecurityError> {
        let mut bytes = [0u8; Self::BYTES];
        getrandom::fill(&mut bytes).map_err(|error| SecurityError::Hashing(error.to_string()))?;
        Ok(Self {
            value: Self::hex(&bytes),
        })
    }

    pub fn from_value(value: &str) -> Self {
        Self {
            value: value.to_owned(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn digest(&self) -> String {
        Self::hex(&Sha256::digest(self.value.as_bytes()))
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
