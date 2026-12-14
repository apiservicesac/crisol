use crisol_core::BoxFuture;

use super::{SmsFailure, SmsGateway};

pub struct LogSmsGateway;

impl SmsGateway for LogSmsGateway {
    fn send<'a>(
        &'a self,
        number: &'a str,
        text: &'a str,
        uuid: &'a str,
    ) -> BoxFuture<'a, Result<(), SmsFailure>> {
        Box::pin(async move {
            tracing::info!(number, text, uuid, "SMS (log only provider)");
            Ok(())
        })
    }
}
