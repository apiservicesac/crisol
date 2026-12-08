//! Test databases for Crisol's test suites.
//!
//! Every test gets its own database, named after the checkout prefix, the
//! run and the test, and dropped when the test ends, even on a panic. Costly
//! starting states (modules installed) are built once per source fingerprint
//! as template databases, and each test clones one.

mod advisory_lock;
mod blocking_runtime;
mod database_template;
mod disposable_database;
mod query_budget;
mod run_lease;
mod smtp_catcher;
mod source_fingerprint;
mod stale_database_sweeper;
mod template_scope;
mod test_cluster;
mod test_database;

pub use database_template::DatabaseTemplate;
pub use disposable_database::DisposableDatabase;
pub use query_budget::QueryBudget;
pub use smtp_catcher::SmtpCatcher;
pub use source_fingerprint::SourceFingerprint;
pub use test_database::TestDatabase;
