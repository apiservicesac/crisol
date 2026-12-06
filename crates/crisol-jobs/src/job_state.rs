/// The states of a `crisol.job`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Waiting for its scheduled date and a free worker.
    Pending,
    /// Claimed by a worker.
    Running,
    Done,
    /// Failed on its last attempt.
    Failed,
    /// Taken out of the queue by hand.
    Cancelled,
}

impl JobState {
    pub fn as_str(self) -> &'static str {
        match self {
            JobState::Pending => "pending",
            JobState::Running => "running",
            JobState::Done => "done",
            JobState::Failed => "failed",
            JobState::Cancelled => "cancelled",
        }
    }
}
