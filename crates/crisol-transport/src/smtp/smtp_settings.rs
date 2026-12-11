#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub password: Option<String>,
    pub encryption: String,
}

impl SmtpSettings {
    pub(crate) const NO_ENCRYPTION: &'static str = "none";
    pub const STARTTLS: &'static str = "starttls";
    pub const STARTTLS_STRICT: &'static str = "starttls_strict";
    pub const SSL: &'static str = "ssl";
    pub(crate) const SSL_STRICT: &'static str = "ssl_strict";

    pub(crate) fn validates_certificate(&self) -> bool {
        matches!(
            self.encryption.as_str(),
            Self::STARTTLS_STRICT | Self::SSL_STRICT
        )
    }
}
