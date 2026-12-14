use crisol_core::BoxFuture;

use super::SmsFailure;

pub trait SmsGateway: Send + Sync {
    fn send<'a>(
        &'a self,
        number: &'a str,
        text: &'a str,
        uuid: &'a str,
    ) -> BoxFuture<'a, Result<(), SmsFailure>>;
}
