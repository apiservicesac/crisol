use crisol_macros::extend;
use crisol_module_base::models::ConfigSettings;

use crate::routes::SmsStatusRoute;
use crate::services::SmsGateways;

#[extend(model = ConfigSettings::NAME)]
pub struct SmsSettings {
    #[field(
        string = "SMS Provider",
        selection = [("log", "Log only (testing)"), ("http", "HTTP gateway")],
        config_parameter = SmsGateways::PROVIDER_PARAMETER
    )]
    pub sms_provider: Option<String>,
    #[field(
        string = "Gateway URL",
        help = "Address the messages are sent to; {{to}}, {{text}} and {{id}} may appear in it.",
        config_parameter = SmsGateways::URL_PARAMETER
    )]
    pub sms_http_url: Option<String>,
    #[field(
        string = "Method",
        selection = [("POST", "POST"), ("GET", "GET")],
        config_parameter = SmsGateways::METHOD_PARAMETER
    )]
    pub sms_http_method: Option<String>,
    #[field(
        string = "Authentication Header",
        help = "One header line sent with every message, e.g. Authorization: Bearer <token>.",
        config_parameter = SmsGateways::AUTH_HEADER_PARAMETER,
        secret
    )]
    pub sms_http_auth_header: Option<String>,
    #[field(
        string = "Body Template",
        help = "JSON body of a POST, where {{to}} is the number, {{text}} the message and {{id}} the reference its delivery reports give back, e.g. {\"to\": \"{{to}}\", \"message\": \"{{text}}\"}.",
        config_parameter = SmsGateways::BODY_PARAMETER
    )]
    pub sms_http_body: Option<String>,
    #[field(
        string = "Delivery Report Token",
        help = "The gateway reports deliveries to /api/v1/sms/status?token=<this token>; leave it empty to refuse every report.",
        config_parameter = SmsStatusRoute::TOKEN_PARAMETER,
        secret
    )]
    pub sms_status_token: Option<String>,
}
