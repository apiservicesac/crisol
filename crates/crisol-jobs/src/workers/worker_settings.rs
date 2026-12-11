use std::time::Duration;

/// How a process runs jobs (`crisol serve --role worker|all`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerSettings {
    /// Jobs run at the same time (Odoo's `max_cron_threads`).
    pub concurrency: usize,
    /// How often an idle worker looks for jobs and due crons.
    pub poll_interval: Duration,
    /// Longest run of a job; a longer one is stopped and counts as failed.
    pub job_timeout: Duration,
    /// How long a claimed job may wait for its worker to lock it before the
    /// recovery may take it back.
    pub lease: Duration,
    /// Names this process in the jobs it runs (`host:pid`).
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
