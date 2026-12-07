//! Every integration test of the crate in one binary, so they all run in
//! parallel.

pub mod access_test;
pub mod activity_test;
pub mod chatter_data_test;
pub mod mail_queue_test;
pub mod notification_test;
pub mod query_budget_test;
mod support;
pub mod template_test;
pub mod tracking_test;
