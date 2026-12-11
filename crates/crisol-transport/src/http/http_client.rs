use std::sync::{Arc, OnceLock};
use std::time::Duration;

use reqwest::header::{HeaderName, HeaderValue};
use reqwest::{Client, Method, redirect};
use rustls::ClientConfig;
use url::{Host, Url};

use super::{EgressPolicy, EgressResolver, HttpRequest, HttpResponse};
use crate::DeliveryFailure;

/// The HTTP client of the requests modules send to services they are
/// configured with (SMS gateways, lookup services), on `reqwest`: TLS
/// checked against the Mozilla roots, no redirects followed, a timeout
/// over the whole exchange, a bounded answer, and only the addresses the
/// process's `EgressPolicy` allows. Like SMTP, it never runs inside a
/// transaction that waits on it longer than `TIMEOUT`.
pub struct HttpClient;

impl HttpClient {
    pub const TIMEOUT: Duration = Duration::from_secs(15);
    pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
    pub const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
    pub const USER_AGENT: &'static str = "Crisol";

    pub async fn send(request: &HttpRequest) -> Result<HttpResponse, DeliveryFailure> {
        Self::send_with(request, Self::TIMEOUT, EgressPolicy::process()).await
    }

    pub async fn send_with(
        request: &HttpRequest,
        timeout: Duration,
        policy: EgressPolicy,
    ) -> Result<HttpResponse, DeliveryFailure> {
        let url = Url::parse(&request.url)
            .map_err(|error| DeliveryFailure::permanent(format!("invalid URL: {error}")))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(DeliveryFailure::permanent(format!(
                "unsupported URL scheme `{}`",
                url.scheme()
            )));
        }
        Self::check_literal_host(&url, policy)?;
        let method = Method::from_bytes(request.method.as_bytes()).map_err(|_| {
            DeliveryFailure::permanent(format!("invalid HTTP method `{}`", request.method))
        })?;
        let mut builder = Self::client(policy)?
            .request(method, url)
            .timeout(timeout)
            .header(reqwest::header::ACCEPT, "application/json")
            .body(request.body.clone());
        for (name, value) in &request.headers {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| DeliveryFailure::permanent(format!("invalid header `{name}`")))?;
            let value = HeaderValue::from_str(value)
                .map_err(|_| DeliveryFailure::permanent(format!("invalid header `{name}`")))?;
            builder = builder.header(name, value);
        }
        let mut response = builder.send().await.map_err(Self::failure)?;
        let status = response.status().as_u16();
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(Self::failure)? {
            if body.len() + chunk.len() > Self::MAX_RESPONSE_BYTES {
                return Err(DeliveryFailure::permanent("the answer is too large"));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(HttpResponse { status, body })
    }

    /// An address written in the URL is never resolved: check it here.
    fn check_literal_host(url: &Url, policy: EgressPolicy) -> Result<(), DeliveryFailure> {
        let address = match url.host() {
            Some(Host::Ipv4(address)) => address.into(),
            Some(Host::Ipv6(address)) => address.into(),
            Some(Host::Domain(_)) => return Ok(()),
            None => return Err(DeliveryFailure::permanent("the URL has no host")),
        };
        if policy.allows(address) {
            Ok(())
        } else {
            Err(EgressPolicy::refusal(&address.to_string()))
        }
    }

    /// One client per policy, built once and shared (connection pool).
    fn client(policy: EgressPolicy) -> Result<Client, DeliveryFailure> {
        static PUBLIC_ONLY: OnceLock<Client> = OnceLock::new();
        static ANY: OnceLock<Client> = OnceLock::new();
        let cell = if policy == EgressPolicy::ANY {
            &ANY
        } else {
            &PUBLIC_ONLY
        };
        if let Some(client) = cell.get() {
            return Ok(client.clone());
        }
        let client = Client::builder()
            .tls_backend_preconfigured(Self::tls())
            .redirect(redirect::Policy::none())
            .connect_timeout(Self::CONNECT_TIMEOUT)
            .user_agent(Self::USER_AGENT)
            .http1_title_case_headers()
            .no_proxy()
            .dns_resolver(Arc::new(EgressResolver { policy }))
            .build()
            .map_err(|error| {
                DeliveryFailure::permanent(format!("cannot build the client: {error}"))
            })?;
        Ok(cell.get_or_init(|| client).clone())
    }

    fn tls() -> ClientConfig {
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth()
    }

    fn failure(error: reqwest::Error) -> DeliveryFailure {
        let mut reason = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            reason = format!("{reason}: {cause}");
            source = cause.source();
        }
        if error.is_timeout() {
            DeliveryFailure::temporary("the server did not answer in time")
        } else if reason.contains("private or local address") {
            DeliveryFailure::permanent(reason)
        } else if error.is_connect() || error.is_request() || error.is_body() {
            DeliveryFailure::temporary(reason)
        } else {
            DeliveryFailure::permanent(reason)
        }
    }
}
