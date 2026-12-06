use crisol_orm::Environment;

use crate::{JobsError, NewJob};

/// Queues jobs inside the caller's transaction (the outbox pattern): the
/// job row commits or rolls back with the work that queued it, so workers
/// only ever see the jobs of committed transactions, and no broker is
/// needed.
pub struct JobQueue;

impl JobQueue {
    pub const MODEL: &'static str = "crisol.job";
    pub const TABLE: &'static str = "crisol_job";

    /// Inserts the job (as the superuser: anyone may queue work) and returns
    /// its id. Its handler must be registered by an installed module.
    pub async fn enqueue(environment: &mut Environment, job: NewJob) -> Result<i64, JobsError> {
        if environment.registry().job_handler(&job.handler).is_none() {
            return Err(JobsError::UnknownHandler(job.handler));
        }
        let mut values = job.values();
        if job.user_id.is_none()
            && let Some(user_id) = environment.user_id()
        {
            values = values.with("user_id", user_id);
        }
        environment.enter_sudo();
        let created = environment.create(Self::MODEL, vec![values]).await;
        environment.leave_sudo();
        created?
            .ids()
            .first()
            .copied()
            .ok_or_else(|| JobsError::Validation("the job was not created".to_owned()))
    }
}
