//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod api_test;
pub mod attachment_api_test;
pub mod module_settings_test;
pub mod query_budget_test;
pub mod second_factor_test;
