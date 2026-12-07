use super::SmsFuture;

/// Sends one text message to one number (E.164 when it could be read).
/// Providers implement it; `SmsGateways` picks the configured one.
pub trait SmsGateway: Send + Sync {
    fn send<'a>(&'a self, number: &'a str, text: &'a str) -> SmsFuture<'a>;
}
