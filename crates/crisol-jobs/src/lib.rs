//! Background jobs and scheduled actions (`docs/10-jobs.md`): the
//! `crisol.job` queue in PostgreSQL, workers that claim jobs with
//! `FOR UPDATE SKIP LOCKED`, retries with a growing wait, recovery of the
//! jobs of dead workers, and the `ir.cron` scheduler.

mod cron;
mod jobs_error;
mod queue;
mod workers;

pub use cron::{CronInterval, CronOutcome, CronScheduler, IntervalUnit};
pub use jobs_error::JobsError;
pub use queue::{
    ClaimedJob, JobClaimer, JobExecutor, JobOutcome, JobQueue, JobRecovery, JobState, NewJob,
    RetryBackoff,
};
pub use workers::{
    JobRuntime, JobWorker, JobWorkerPool, SchedulerWorker, Shutdown, WorkerSettings,
};
