/// One recipient of an SMS: a contact, a number, or both.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SmsRecipient {
    pub partner_id: Option<i64>,
    pub number: Option<String>,
}
