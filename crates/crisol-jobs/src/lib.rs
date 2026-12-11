//! Background jobs and scheduled actions (`docs/10-jobs.md`): the
//! `crisol.job` queue in PostgreSQL, workers that claim jobs with
//! `FOR UPDATE SKIP LOCKED`, retries with a growing wait, recovery of the
//! jobs of dead workers, and the `ir.cron` scheduler.

mod cron;
mod jobs_error;
mod models;
mod queue;
mod workers;

pub(crate) use cron::CronOutcome;
pub use cron::{CronInterval, CronScheduler, IntervalUnit};
pub use jobs_error::JobsError;
pub use models::{Cron, CronTrigger, Job};
pub use queue::{
    ClaimedJob, JobClaimer, JobExecutor, JobOutcome, JobQueue, JobRecovery, JobState, NewJob,
    RetryBackoff,
};
pub(crate) use workers::JobWorker;
pub(crate) use workers::SchedulerWorker;
pub use workers::{JobRuntime, JobWorkerPool, Shutdown, WorkerSettings};
