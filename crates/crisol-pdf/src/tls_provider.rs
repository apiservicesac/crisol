/// The process-wide cryptography of rustls: reqwest is built without a provider
/// of its own, so one must be installed before any TLS client exists.
pub struct TlsProvider;

impl TlsProvider {
    /// Installs the provider of rustls' enabled features (ring) as the process
    /// default unless one is already installed: building a client configuration
    /// is what makes rustls install it.
    pub fn ensure_installed() {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            let _configuration = rustls::ClientConfig::builder();
        }
    }
}
