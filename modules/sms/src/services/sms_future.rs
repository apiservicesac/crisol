use std::future::Future;
use std::pin::Pin;

use super::SmsFailure;

/// What an `SmsGateway` answers for one message.
pub type SmsFuture<'a> = Pin<Box<dyn Future<Output = Result<(), SmsFailure>> + Send + 'a>>;
