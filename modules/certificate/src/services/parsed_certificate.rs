use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCertificate {
    pub content_format: &'static str,
    pub der: Vec<u8>,
    pub private_key: Option<Vec<u8>>,
    pub date_start: DateTime<Utc>,
    pub date_end: DateTime<Utc>,
    pub serial_number: String,
    pub subject_common_name: String,
}
