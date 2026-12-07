use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use ipnet::IpNet;

use crate::server_role::ServerRole;

/// The options of `crisol serve`.
pub struct ServeOptions {
    pub role: ServerRole,
    pub listen: SocketAddr,
    pub web_directory: Option<PathBuf>,
    pub secure_cookie: bool,
    pub trusted_proxies: Vec<IpNet>,
    pub allow_private_egress: bool,
    pub filestore: PathBuf,
    pub max_upload_bytes: usize,
    pub job_workers: usize,
    pub job_timeout: Duration,
    /// Connections to PostgreSQL at most.
    pub db_pool_size: u32,
    /// How long a request waits for a connection.
    pub db_acquire_timeout: Duration,
    /// DevTools address of the Chromium printing reports, if any.
    pub pdf_engine_url: Option<String>,
}
