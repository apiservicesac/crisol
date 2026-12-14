use crisol_core::BoxFuture;
use crisol_transport::{DeliveryFailure, HttpClient, HttpRequest};

use super::{SmsFailure, SmsGateway};

pub struct HttpSmsGateway {
    pub url: String,
    pub method: String,
    pub auth_header: Option<(String, String)>,
    pub body_template: String,
}

impl HttpSmsGateway {
    pub const TO: &'static str = "{{to}}";
    pub const TEXT: &'static str = "{{text}}";
    pub const ID: &'static str = "{{id}}";
    pub const GET: &'static str = "GET";
    pub const DEFAULT_BODY: &'static str = r#"{"to": "{{to}}", "text": "{{text}}"}"#;
    pub const REASON_LENGTH: usize = 300;

    pub fn parse_header(line: &str) -> Option<(String, String)> {
        let (name, value) = line.split_once(':')?;
        let name = name.trim();
        (!name.is_empty()).then(|| (name.to_owned(), value.trim().to_owned()))
    }

    pub fn request(&self, number: &str, text: &str, uuid: &str) -> HttpRequest {
        let url = self
            .url
            .replace(Self::TO, &Self::url_encoded(number))
            .replace(Self::TEXT, &Self::url_encoded(text))
            .replace(Self::ID, &Self::url_encoded(uuid));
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
            .replace(Self::TEXT, &Self::json_escaped(text))
            .replace(Self::ID, &Self::json_escaped(uuid));
        request.body("application/json", body.into_bytes())
    }

    fn url_encoded(text: &str) -> String {
        url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
    }

    fn json_escaped(text: &str) -> String {
        let quoted = serde_json::Value::String(text.to_owned()).to_string();
        quoted[1..quoted.len() - 1].to_owned()
    }
}

impl SmsGateway for HttpSmsGateway {
    fn send<'a>(
        &'a self,
        number: &'a str,
        text: &'a str,
        uuid: &'a str,
    ) -> BoxFuture<'a, Result<(), SmsFailure>> {
        Box::pin(async move {
            let response = HttpClient::send(&self.request(number, text, uuid))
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
