use crisol_transport::DeliveryFailure;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsFailure {
    pub failure_type: &'static str,
    pub delivery: DeliveryFailure,
}

impl SmsFailure {
    pub const SERVER: &'static str = "sms_server";
    pub const ACCOUNT: &'static str = "sms_acc";
    pub const NUMBER_MISSING: &'static str = "sms_number_missing";

    pub fn server(delivery: DeliveryFailure) -> Self {
        Self {
            failure_type: Self::SERVER,
            delivery,
        }
    }

    pub fn account(reason: impl Into<String>) -> Self {
        Self {
            failure_type: Self::ACCOUNT,
            delivery: DeliveryFailure::permanent(reason),
        }
    }

    pub fn number_missing() -> Self {
        Self {
            failure_type: Self::NUMBER_MISSING,
            delivery: DeliveryFailure::permanent(String::new()),
        }
    }
}
