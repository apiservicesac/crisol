use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use url::Url;

use super::{ChunkedBody, HttpFailure, HttpRequest, HttpResponse};

/// A small HTTP/1.1 client for the requests modules send to services they
/// are configured with (SMS gateways, lookup services): one request per
/// connection, TLS checked against the Mozilla roots, a timeout over the
/// whole exchange and a bounded answer. Like SMTP, it never runs inside a
/// transaction that waits on it longer than `TIMEOUT`.
pub struct HttpClient;

impl HttpClient {
    pub const TIMEOUT: Duration = Duration::from_secs(15);
    pub const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
    pub const USER_AGENT: &'static str = "Crisol";
    pub const MAX_HEADERS: usize = 64;

    pub async fn send(request: &HttpRequest) -> Result<HttpResponse, HttpFailure> {
        Self::send_within(request, Self::TIMEOUT).await
    }

    pub async fn send_within(
        request: &HttpRequest,
        timeout: Duration,
    ) -> Result<HttpResponse, HttpFailure> {
        tokio::time::timeout(timeout, Self::exchange(request))
            .await
            .map_err(|_| HttpFailure::temporary("the server did not answer in time"))?
    }

    async fn exchange(request: &HttpRequest) -> Result<HttpResponse, HttpFailure> {
        let url = Url::parse(&request.url)
            .map_err(|error| HttpFailure::permanent(format!("invalid URL: {error}")))?;
        let secure = match url.scheme() {
            "https" => true,
            "http" => false,
            scheme => {
                return Err(HttpFailure::permanent(format!(
                    "unsupported URL scheme `{scheme}`"
                )));
            }
        };
        let host = url
            .host_str()
            .ok_or_else(|| HttpFailure::permanent("the URL has no host"))?
            .to_owned();
        let port = url
            .port_or_known_default()
            .ok_or_else(|| HttpFailure::permanent("the URL has no port"))?;
        let message = Self::message(request, &url, &host)?;
        let stream = TcpStream::connect((host.trim_matches(['[', ']']), port))
            .await
            .map_err(|error| {
                HttpFailure::temporary(format!("cannot connect to {host}: {error}"))
            })?;
        let raw = if secure {
            let server_name = ServerName::try_from(host.trim_matches(['[', ']']).to_owned())
                .map_err(|error| HttpFailure::permanent(format!("invalid host: {error}")))?;
            let tls = Self::connector()
                .connect(server_name, stream)
                .await
                .map_err(|error| HttpFailure::temporary(format!("TLS error: {error}")))?;
            Self::round_trip(tls, &message).await?
        } else {
            Self::round_trip(stream, &message).await?
        };
        Self::parse(&raw)
    }

    fn connector() -> TlsConnector {
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let config = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        TlsConnector::from(Arc::new(config))
    }

    /// The request as sent: request line, headers (refused when they hold
    /// a line break) and body.
    fn message(request: &HttpRequest, url: &Url, host: &str) -> Result<Vec<u8>, HttpFailure> {
        let breaks = |text: &str| text.contains(['\r', '\n']);
        if request.method.is_empty() || !request.method.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(HttpFailure::permanent(format!(
                "invalid HTTP method `{}`",
                request.method
            )));
        }
        let mut target = url.path().to_owned();
        if let Some(query) = url.query() {
            target.push('?');
            target.push_str(query);
        }
        let authority = match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        };
        let mut head = format!(
            "{} {target} HTTP/1.1\r\nHost: {authority}\r\nUser-Agent: {}\r\nAccept: application/json\r\nConnection: close\r\nContent-Length: {}\r\n",
            request.method,
            Self::USER_AGENT,
            request.body.len()
        );
        for (name, value) in &request.headers {
            if name.is_empty() || breaks(name) || breaks(value) || name.contains(':') {
                return Err(HttpFailure::permanent(format!("invalid header `{name}`")));
            }
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        let mut message = head.into_bytes();
        message.extend_from_slice(&request.body);
        Ok(message)
    }

    async fn round_trip<Stream>(mut stream: Stream, message: &[u8]) -> Result<Vec<u8>, HttpFailure>
    where
        Stream: AsyncRead + AsyncWrite + Unpin,
    {
        let lost =
            |error: std::io::Error| HttpFailure::temporary(format!("connection lost: {error}"));
        stream.write_all(message).await.map_err(lost)?;
        stream.flush().await.map_err(lost)?;
        let mut raw = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            let read = match stream.read(&mut buffer).await {
                Ok(read) => read,
                // A TLS peer closing without close_notify after a complete answer.
                Err(error)
                    if error.kind() == std::io::ErrorKind::UnexpectedEof && !raw.is_empty() =>
                {
                    0
                }
                Err(error) => return Err(lost(error)),
            };
            if read == 0 {
                return Ok(raw);
            }
            raw.extend_from_slice(&buffer[..read]);
            if raw.len() > Self::MAX_RESPONSE_BYTES {
                return Err(HttpFailure::permanent("the answer is too large"));
            }
        }
    }

    fn parse(raw: &[u8]) -> Result<HttpResponse, HttpFailure> {
        let mut headers = [httparse::EMPTY_HEADER; Self::MAX_HEADERS];
        let mut response = httparse::Response::new(&mut headers);
        let head_length = match response.parse(raw) {
            Ok(httparse::Status::Complete(length)) => length,
            Ok(httparse::Status::Partial) => {
                return Err(HttpFailure::temporary("the answer was cut short"));
            }
            Err(error) => return Err(HttpFailure::permanent(format!("malformed answer: {error}"))),
        };
        let status = response.code.unwrap_or_default();
        let header = |name: &str| {
            response
                .headers
                .iter()
                .find(|header| header.name.eq_ignore_ascii_case(name))
                .map(|header| {
                    String::from_utf8_lossy(header.value)
                        .trim()
                        .to_ascii_lowercase()
                })
        };
        let rest = &raw[head_length..];
        let body = if header("transfer-encoding").is_some_and(|value| value.contains("chunked")) {
            ChunkedBody::decode(rest)?
        } else {
            match header("content-length").and_then(|length| length.parse::<usize>().ok()) {
                Some(length) if length <= rest.len() => rest[..length].to_vec(),
                Some(_) => return Err(HttpFailure::temporary("the answer was cut short")),
                None => rest.to_vec(),
            }
        };
        Ok(HttpResponse { status, body })
    }
}
