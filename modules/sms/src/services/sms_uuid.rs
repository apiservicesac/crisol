pub struct SmsUuid;

impl SmsUuid {
    const BYTES: usize = 16;

    pub fn generate() -> String {
        let mut bytes = [0_u8; Self::BYTES];
        if getrandom::fill(&mut bytes).is_err() {
            let fallback = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos());
            bytes.copy_from_slice(&fallback.to_le_bytes());
        }
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
