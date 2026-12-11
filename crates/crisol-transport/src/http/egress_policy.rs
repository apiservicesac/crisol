use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::DeliveryFailure;

// Administrators set gateway and mail addresses: private ones would expose the host network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EgressPolicy {
    allow_private: bool,
}

impl EgressPolicy {
    pub const PUBLIC_ONLY: Self = Self {
        allow_private: false,
    };
    pub const ANY: Self = Self {
        allow_private: true,
    };

    pub fn process() -> Self {
        if Self::switch().load(Ordering::Relaxed) {
            Self::ANY
        } else {
            Self::PUBLIC_ONLY
        }
    }

    pub fn allow_private_networks() {
        Self::switch().store(true, Ordering::Relaxed);
    }

    pub fn allows(self, address: IpAddr) -> bool {
        self.allow_private || Self::is_public(address)
    }

    pub async fn resolve(self, host: &str, port: u16) -> Result<Vec<SocketAddr>, DeliveryFailure> {
        let host = host.trim_matches(['[', ']']);
        let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
            .await
            .map_err(|error| DeliveryFailure::temporary(format!("cannot resolve {host}: {error}")))?
            .collect();
        let allowed: Vec<SocketAddr> = addresses
            .iter()
            .copied()
            .filter(|address| self.allows(address.ip()))
            .collect();
        if allowed.is_empty() && !addresses.is_empty() {
            return Err(Self::refusal(host));
        }
        Ok(allowed)
    }

    pub fn refusal(host: &str) -> DeliveryFailure {
        DeliveryFailure::permanent(format!(
            "{host} is a private or local address, which outgoing requests may not reach"
        ))
    }

    pub fn is_public(address: IpAddr) -> bool {
        match address.to_canonical() {
            IpAddr::V4(address) => Self::is_public_v4(address),
            IpAddr::V6(address) => Self::is_public_v6(address),
        }
    }

    fn is_public_v4(address: Ipv4Addr) -> bool {
        let [first, second, third, _] = address.octets();
        !(address.is_unspecified()
            || address.is_loopback()
            || address.is_private()
            || address.is_link_local()
            || address.is_broadcast()
            || address.is_documentation()
            || address.is_multicast()
            || first == 0
            || first >= 240
            || (first == 100 && (64..128).contains(&second))
            || (first == 192 && second == 0 && third == 0)
            || (first == 198 && (18..20).contains(&second)))
    }

    fn is_public_v6(address: Ipv6Addr) -> bool {
        let first = address.segments()[0];
        !(address.is_unspecified()
            || address.is_loopback()
            || address.is_multicast()
            || (first & 0xfe00) == 0xfc00
            || (first & 0xffc0) == 0xfe80
            || (first == 0x2001 && address.segments()[1] == 0x0db8))
    }

    fn switch() -> &'static AtomicBool {
        static ALLOW_PRIVATE: AtomicBool = AtomicBool::new(false);
        &ALLOW_PRIVATE
    }
}
