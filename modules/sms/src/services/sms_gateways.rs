use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};

use super::{HttpSmsGateway, LogSmsGateway, SmsFailure, SmsGateway};

/// The gateway the settings name (`sms.provider` and the `sms.http.*`
/// parameters).
pub struct SmsGateways;

impl SmsGateways {
    pub const PROVIDER_PARAMETER: &'static str = "sms.provider";
    pub const URL_PARAMETER: &'static str = "sms.http.url";
    pub const METHOD_PARAMETER: &'static str = "sms.http.method";
    pub const AUTH_HEADER_PARAMETER: &'static str = "sms.http.auth_header";
    pub const BODY_PARAMETER: &'static str = "sms.http.body";
    pub const LOG: &'static str = "log";
    pub const HTTP: &'static str = "http";
    pub const DEFAULT_METHOD: &'static str = "POST";
    pub const NO_PROVIDER: &'static str =
        "No SMS provider is configured: choose one in Settings > General Settings > Contacts.";
    pub const NO_URL: &'static str = "The HTTP SMS gateway has no URL.";

    /// The configured gateway, or the failure every message gets without one.
    pub async fn configured(
        environment: &mut Environment,
    ) -> Result<Result<Box<dyn SmsGateway>, SmsFailure>, OrmError> {
        let provider = ConfigParameters::get_str(environment, Self::PROVIDER_PARAMETER).await?;
        match provider.as_deref() {
            Some(Self::LOG) => Ok(Ok(Box::new(LogSmsGateway))),
            Some(Self::HTTP) => {
                let Some(url) = ConfigParameters::get_str(environment, Self::URL_PARAMETER).await?
                else {
                    return Ok(Err(SmsFailure::account(Self::NO_URL)));
                };
                let method = ConfigParameters::get_str(environment, Self::METHOD_PARAMETER)
                    .await?
                    .unwrap_or_else(|| Self::DEFAULT_METHOD.to_owned());
                let auth_header =
                    ConfigParameters::get_str(environment, Self::AUTH_HEADER_PARAMETER)
                        .await?
                        .and_then(|line| HttpSmsGateway::parse_header(&line));
                let body_template = ConfigParameters::get_str(environment, Self::BODY_PARAMETER)
                    .await?
                    .unwrap_or_else(|| HttpSmsGateway::DEFAULT_BODY.to_owned());
                Ok(Ok(Box::new(HttpSmsGateway {
                    url,
                    method: method.to_uppercase(),
                    auth_header,
                    body_template,
                })))
            }
            _ => Ok(Err(SmsFailure::account(Self::NO_PROVIDER))),
        }
    }
}
