use reqwest::dns::{Name, Resolve, Resolving};

use super::EgressPolicy;

/// The resolver of `HttpClient`: the addresses of a host name that its
/// `EgressPolicy` allows, checked when the connection is made.
pub(crate) struct EgressResolver {
    pub policy: EgressPolicy,
}

impl Resolve for EgressResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let policy = self.policy;
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addresses = policy
                .resolve(&host, 0)
                .await
                .map_err(|failure| failure.reason)?;
            let addresses: Box<dyn Iterator<Item = std::net::SocketAddr> + Send> =
                Box::new(addresses.into_iter());
            Ok(addresses)
        })
    }
}
