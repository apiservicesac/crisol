use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use ipnet::IpNet;

use crate::ServerState;

/// The client address and host behind reverse proxies, trusted only from
/// the proxies the server was told about (`--trusted-proxies`): from any
/// other peer the `X-Forwarded-*` and `X-Real-IP` headers a client sent
/// are dropped and `X-Real-IP` becomes the peer's address. From a trusted
/// proxy, `X-Forwarded-For` becomes the rightmost address that is not a
/// trusted proxy itself, so a client cannot choose it by prepending one.
/// Everything reading the client (`RequestClient`, `RequestBaseUrl`)
/// then reads headers it can believe.
pub(crate) struct ForwardedHeaders;

impl ForwardedHeaders {
    pub(crate) const FORWARDED_FOR: &'static str = "x-forwarded-for";
    pub(crate) const FORWARDED_HOST: &'static str = "x-forwarded-host";
    pub(crate) const FORWARDED_PROTOCOL: &'static str = "x-forwarded-proto";
    pub(crate) const REAL_IP: &'static str = "x-real-ip";

    pub(crate) async fn normalize(
        State(state): State<ServerState>,
        mut request: Request,
        next: Next,
    ) -> Response {
        let peer = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip());
        let trusted = &state.trusted_proxies;
        let headers = request.headers_mut();
        match peer {
            Some(peer) if Self::is_trusted(trusted, peer) => {
                let client = Self::forwarded_client(headers, trusted).unwrap_or(peer);
                Self::set(headers, Self::FORWARDED_FOR, &client.to_string());
            }
            _ => {
                for name in [
                    Self::FORWARDED_FOR,
                    Self::FORWARDED_HOST,
                    Self::FORWARDED_PROTOCOL,
                    Self::REAL_IP,
                ] {
                    headers.remove(name);
                }
                if let Some(peer) = peer {
                    Self::set(headers, Self::REAL_IP, &peer.to_string());
                }
            }
        }
        next.run(request).await
    }

    fn is_trusted(trusted: &[IpNet], address: IpAddr) -> bool {
        trusted.iter().any(|network| network.contains(&address))
    }

    /// The rightmost forwarded address that is not a trusted proxy.
    fn forwarded_client(headers: &HeaderMap, trusted: &[IpNet]) -> Option<IpAddr> {
        let forwarded: Vec<IpAddr> = headers
            .get_all(Self::FORWARDED_FOR)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(','))
            .filter_map(|address| address.trim().parse().ok())
            .collect();
        forwarded
            .iter()
            .rev()
            .find(|address| !Self::is_trusted(trusted, **address))
            .or(forwarded.first())
            .copied()
            .or_else(|| {
                headers
                    .get(Self::REAL_IP)
                    .and_then(|value| value.to_str().ok())
                    .and_then(|address| address.trim().parse().ok())
            })
    }

    fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
        if let Ok(value) = HeaderValue::from_str(value) {
            headers.insert(name, value);
        }
    }
}
