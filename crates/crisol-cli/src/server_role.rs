use clap::ValueEnum;

/// What a `crisol serve` process does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ServerRole {
    /// The API and the web client only (to scale behind a load balancer).
    Web,
    /// Background jobs and scheduled actions only.
    Worker,
    /// Both, in one process (development and small installations).
    All,
}

impl ServerRole {
    pub(crate) fn serves_web(self) -> bool {
        matches!(self, ServerRole::Web | ServerRole::All)
    }

    pub(crate) fn runs_jobs(self) -> bool {
        matches!(self, ServerRole::Worker | ServerRole::All)
    }
}
