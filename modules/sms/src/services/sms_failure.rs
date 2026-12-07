use crisol_transport::DeliveryFailure;

/// Why the gateway did not take a message: Odoo's failure type and the
/// delivery failure (reason, and whether trying again later may work).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsFailure {
    pub failure_type: &'static str,
    pub delivery: DeliveryFailure,
}

impl SmsFailure {
    pub const SERVER: &'static str = "sms_server";
    pub const ACCOUNT: &'static str = "sms_acc";
    pub const NUMBER_MISSING: &'static str = "sms_number_missing";

    /// The gateway or the connection failed; `temporary` failures are retried.
    pub fn server(delivery: DeliveryFailure) -> Self {
        Self {
            failure_type: Self::SERVER,
            delivery,
        }
    }

    /// No gateway is configured (Odoo's "Unregistered Account").
    pub fn account(reason: impl Into<String>) -> Self {
        Self {
            failure_type: Self::ACCOUNT,
            delivery: DeliveryFailure::permanent(reason),
        }
    }

    /// The message has no number to send it to.
    pub fn number_missing() -> Self {
        Self {
            failure_type: Self::NUMBER_MISSING,
            delivery: DeliveryFailure::permanent(String::new()),
        }
    }
}
