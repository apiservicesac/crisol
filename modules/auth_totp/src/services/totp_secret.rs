use super::Base32;

pub struct TotpSecret;

impl TotpSecret {
    pub const BYTES: usize = 20;
    pub const GROUP: usize = 4;

    pub fn generate() -> Result<String, String> {
        let mut bytes = [0u8; Self::BYTES];
        getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
        Ok(Self::grouped(&Base32::encode(&bytes)))
    }

    pub fn grouped(secret: &str) -> String {
        secret
            .as_bytes()
            .chunks(Self::GROUP)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn compact(secret: &str) -> String {
        secret
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>()
            .to_uppercase()
    }
}
