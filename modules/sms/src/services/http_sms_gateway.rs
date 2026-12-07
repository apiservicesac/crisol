use crisol_core::BoxFuture;
use crisol_transport::{DeliveryFailure, HttpClient, HttpRequest};

use super::{SmsFailure, SmsGateway};

/// The generic HTTP provider: one request per message to the configured
/// URL. `{{to}}` and `{{text}}` are replaced by the number and the message,
/// URL-encoded in the URL and JSON-escaped in the body (which a POST
/// sends as `application/json`). A 2xx answer means the gateway took the
/// message; 429, 5xx and connection failures are retried later, any other
/// answer fails the message with the gateway's reply as its reason.
pub struct HttpSmsGateway {
    pub url: String,
    pub method: String,
    pub auth_header: Option<(String, String)>,
    pub body_template: String,
}

impl HttpSmsGateway {
    pub const TO: &'static str = "{{to}}";
    pub const TEXT: &'static str = "{{text}}";
    pub const GET: &'static str = "GET";
    pub const DEFAULT_BODY: &'static str = r#"{"to": "{{to}}", "text": "{{text}}"}"#;
    /// How much of a refusal is kept as the failure reason.
    pub const REASON_LENGTH: usize = 300;

    /// `Name: value` → the header, `None` for a blank line.
    pub fn parse_header(line: &str) -> Option<(String, String)> {
        let (name, value) = line.split_once(':')?;
        let name = name.trim();
        (!name.is_empty()).then(|| (name.to_owned(), value.trim().to_owned()))
    }

    /// The request of one message.
    pub fn request(&self, number: &str, text: &str) -> HttpRequest {
        let url = self
            .url
            .replace(Self::TO, &Self::url_encoded(number))
            .replace(Self::TEXT, &Self::url_encoded(text));
        let mut request = HttpRequest::new(&self.method, &url);
        if let Some((name, value)) = &self.auth_header {
            request = request.header(name, value);
        }
        if self.method == Self::GET {
            return request;
        }
        let body = self
            .body_template
            .replace(Self::TO, &Self::json_escaped(number))
            .replace(Self::TEXT, &Self::json_escaped(text));
        request.body("application/json", body.into_bytes())
    }

    fn url_encoded(text: &str) -> String {
        url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
    }

    /// The text inside a JSON string, without its quotes.
    fn json_escaped(text: &str) -> String {
        let quoted = serde_json::Value::String(text.to_owned()).to_string();
        quoted[1..quoted.len() - 1].to_owned()
    }
}

impl SmsGateway for HttpSmsGateway {
    fn send<'a>(&'a self, number: &'a str, text: &'a str) -> BoxFuture<'a, Result<(), SmsFailure>> {
        Box::pin(async move {
            let response = HttpClient::send(&self.request(number, text))
                .await
                .map_err(SmsFailure::server)?;
            if response.is_success() {
                return Ok(());
            }
            let reply: String = response.text().chars().take(Self::REASON_LENGTH).collect();
            let reason = format!("The gateway answered {}: {}", response.status, reply.trim());
            Err(SmsFailure::server(if response.is_temporary_failure() {
                DeliveryFailure::temporary(reason)
            } else {
                DeliveryFailure::permanent(reason)
            }))
        })
    }
}
