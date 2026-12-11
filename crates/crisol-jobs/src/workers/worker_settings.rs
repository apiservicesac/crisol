use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerSettings {
    pub concurrency: usize,
    pub poll_interval: Duration,
    pub job_timeout: Duration,
    pub lease: Duration,
    pub name: String,
}

impl WorkerSettings {
    pub const DEFAULT_CONCURRENCY: usize = 2;
    pub(crate) const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(1);
    pub const DEFAULT_JOB_TIMEOUT: Duration = Duration::from_secs(15 * 60);
    pub(crate) const DEFAULT_LEASE: Duration = Duration::from_secs(5 * 60);

    pub fn new(name: &str) -> Self {
        Self {
            concurrency: Self::DEFAULT_CONCURRENCY,
            poll_interval: Self::DEFAULT_POLL_INTERVAL,
            job_timeout: Self::DEFAULT_JOB_TIMEOUT,
            lease: Self::DEFAULT_LEASE,
            name: name.to_owned(),
        }
    }
}
