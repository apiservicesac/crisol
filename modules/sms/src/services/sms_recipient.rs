#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SmsRecipient {
    pub partner_id: Option<i64>,
    pub number: Option<String>,
}
