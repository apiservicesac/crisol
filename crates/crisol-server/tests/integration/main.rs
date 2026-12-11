//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod api_snapshot_test;
pub mod attachment_api_test;
pub mod http_api_test;
pub mod module_settings_test;
pub mod permission_api_test;
pub mod query_budget_test;
pub mod record_api_test;
pub mod report_api_test;
pub mod second_factor_test;
pub mod session_api_test;
mod support;
pub mod view_api_test;
pub mod web_client_test;
