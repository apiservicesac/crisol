use chrono::{DateTime, Utc};
use crisol_core::{BoxFuture, CodeTerm};
use crisol_orm::{Environment, OrmError};

pub trait DigestKpi: Send + Sync {
    /// The boolean field of `digest.digest` that turns the figure on.
    fn field(&self) -> &'static str;

    fn label(&self) -> CodeTerm;

    fn value<'a>(
        &'a self,
        environment: &'a mut Environment,
        company: i64,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> BoxFuture<'a, Result<f64, OrmError>>;
}
