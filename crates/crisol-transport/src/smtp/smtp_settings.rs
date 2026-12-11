/// How to reach one SMTP server (an `ir.mail_server`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub password: Option<String>,
    /// One of Odoo's `smtp_encryption` values.
    pub encryption: String,
}

impl SmtpSettings {
    pub(crate) const NO_ENCRYPTION: &'static str = "none";
    pub const STARTTLS: &'static str = "starttls";
    pub const STARTTLS_STRICT: &'static str = "starttls_strict";
    pub const SSL: &'static str = "ssl";
    pub(crate) const SSL_STRICT: &'static str = "ssl_strict";

    /// Whether the server's certificate is checked (the `_strict` variants).
    pub(crate) fn validates_certificate(&self) -> bool {
        matches!(
            self.encryption.as_str(),
            Self::STARTTLS_STRICT | Self::SSL_STRICT
        )
    }
}
