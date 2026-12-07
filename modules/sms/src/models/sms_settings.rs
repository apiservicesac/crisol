use crisol_macros::extend;

/// Where SMS go (General Settings ▸ Contacts ▸ Send SMS): no gateway, a log
/// line per message (to try it out), or an HTTP gateway described by its
/// URL, method, authentication header and JSON body, whose `{{to}}` and
/// `{{text}}` are the number and the message.
#[extend(model = "res.config.settings")]
pub struct SmsSettings {
    #[field(
        string = "SMS Provider",
        selection = [("log", "Log only (testing)"), ("http", "HTTP gateway")],
        config_parameter = "sms.provider"
    )]
    pub sms_provider: Option<String>,
    #[field(
        string = "Gateway URL",
        help = "Address the messages are sent to; {{to}} and {{text}} may appear in it.",
        config_parameter = "sms.http.url"
    )]
    pub sms_http_url: Option<String>,
    #[field(
        string = "Method",
        selection = [("POST", "POST"), ("GET", "GET")],
        config_parameter = "sms.http.method"
    )]
    pub sms_http_method: Option<String>,
    #[field(
        string = "Authentication Header",
        help = "One header line sent with every message, e.g. Authorization: Bearer <token>.",
        config_parameter = "sms.http.auth_header",
        secret
    )]
    pub sms_http_auth_header: Option<String>,
    #[field(
        string = "Body Template",
        help = "JSON body of a POST, where {{to}} is the number and {{text}} the message, e.g. {\"to\": \"{{to}}\", \"message\": \"{{text}}\"}.",
        config_parameter = "sms.http.body"
    )]
    pub sms_http_body: Option<String>,
}
