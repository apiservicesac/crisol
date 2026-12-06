//! Background jobs and scheduled actions (`docs/10-jobs.md`): the
//! `crisol.job` queue in PostgreSQL, workers that claim jobs with
//! `FOR UPDATE SKIP LOCKED`, retries with a growing wait, recovery of the
//! jobs of dead workers, and the `ir.cron` scheduler.

mod claimed_job;
mod cron_interval;
mod cron_outcome;
mod cron_scheduler;
mod interval_unit;
mod job_claimer;
mod job_outcome;
mod job_queue;
mod job_recovery;
mod job_state;
mod jobs_error;
mod new_job;
mod retry_backoff;

pub use claimed_job::ClaimedJob;
pub use cron_interval::CronInterval;
pub use cron_outcome::CronOutcome;
pub use cron_scheduler::CronScheduler;
pub use interval_unit::IntervalUnit;
pub use job_claimer::JobClaimer;
pub use job_outcome::JobOutcome;
pub use job_queue::JobQueue;
pub use job_recovery::JobRecovery;
pub use job_state::JobState;
pub use jobs_error::JobsError;
pub use new_job::NewJob;
pub use retry_backoff::RetryBackoff;
