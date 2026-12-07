/// Why the gateway did not take a message: Odoo's failure type, the
/// reason, and whether trying again later may work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsFailure {
    pub failure_type: &'static str,
    pub reason: String,
    pub temporary: bool,
}

impl SmsFailure {
    pub const SERVER: &'static str = "sms_server";
    pub const ACCOUNT: &'static str = "sms_acc";
    pub const NUMBER_FORMAT: &'static str = "sms_number_format";
    pub const NUMBER_MISSING: &'static str = "sms_number_missing";

    /// The gateway or the connection failed; `temporary` failures are retried.
    pub fn server(reason: impl Into<String>, temporary: bool) -> Self {
        Self {
            failure_type: Self::SERVER,
            reason: reason.into(),
            temporary,
        }
    }

    /// No gateway is configured (Odoo's "Unregistered Account").
    pub fn account(reason: impl Into<String>) -> Self {
        Self {
            failure_type: Self::ACCOUNT,
            reason: reason.into(),
            temporary: false,
        }
    }
}
