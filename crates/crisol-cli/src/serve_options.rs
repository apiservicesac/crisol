use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use ipnet::IpNet;

use crate::pdf_engine_choice::PdfEngineChoice;
use crate::server_role::ServerRole;

/// The options of `crisol serve`.
pub(crate) struct ServeOptions {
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
    /// The engine printing reports as PDF.
    pub pdf_engine: PdfEngineChoice,
    /// The `paper-muncher` program, when not the one on PATH.
    pub paper_muncher_path: Option<PathBuf>,
}
