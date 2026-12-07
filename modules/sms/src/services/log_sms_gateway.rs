use super::{SmsFuture, SmsGateway};

/// The "Log only" provider: every message becomes a line of the server log
/// and counts as sent, to try SMS out without a gateway.
pub struct LogSmsGateway;

impl SmsGateway for LogSmsGateway {
    fn send<'a>(&'a self, number: &'a str, text: &'a str) -> SmsFuture<'a> {
        Box::pin(async move {
            tracing::info!(number, text, "SMS (log only provider)");
            Ok(())
        })
    }
}
