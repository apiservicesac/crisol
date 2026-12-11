use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use ipnet::IpNet;

use crate::RequestHeaders;
use crate::ServerState;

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

    // The rightmost untrusted address: a client cannot choose it by prepending one.
    fn forwarded_client(headers: &HeaderMap, trusted: &[IpNet]) -> Option<IpAddr> {
        let forwarded: Vec<IpAddr> = RequestHeaders::texts(headers, Self::FORWARDED_FOR)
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
                RequestHeaders::text(headers, Self::REAL_IP)
                    .and_then(|address| address.trim().parse().ok())
            })
    }

    fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
        if let Ok(value) = HeaderValue::from_str(value) {
            headers.insert(name, value);
        }
    }
}
