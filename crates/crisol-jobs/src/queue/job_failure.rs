use std::time::Duration;

use crisol_orm::OrmError;
use thiserror::Error;
use tokio::task::JoinError;

use crate::JobsError;

#[derive(Debug, Error)]
pub enum JobFailure {
    #[error(transparent)]
    Preparation(JobsError),
    #[error(transparent)]
    Handler(OrmError),
    #[error("The job ran longer than {} seconds.", .0.as_secs())]
    Timeout(Duration),
    #[error("The job handler stopped: {0}")]
    Stopped(JoinError),
    #[error(transparent)]
    Commit(JobsError),
}
