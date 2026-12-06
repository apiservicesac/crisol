//! Every integration test of the crate in one binary, so they all run in
//! parallel.

pub mod cron_test;
pub mod queue_test;
mod support;
pub mod worker_test;
