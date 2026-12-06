use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use crate::server_role::ServerRole;

/// The options of `crisol serve`.
pub struct ServeOptions {
    pub role: ServerRole,
    pub listen: SocketAddr,
    pub web_directory: Option<PathBuf>,
    pub secure_cookie: bool,
    pub filestore: PathBuf,
    pub max_upload_bytes: usize,
    pub job_workers: usize,
    pub job_timeout: Duration,
}
