//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod access_explain_test;
pub mod api_keys_test;
pub mod apps_test;
pub mod autovacuum_test;
pub mod companies_test;
pub mod config_parameter_test;
pub mod contacts_test;
pub mod currency_rates_test;
pub mod data_characters_test;
pub mod default_value_test;
pub mod field_access_link_test;
pub mod grant_operations_test;
pub mod http_client_test;
pub mod jobs_test;
pub mod mail_server_test;
pub mod new_user_groups_test;
pub mod own_password_change_test;
pub mod paper_format_test;
pub mod query_budget_test;
pub mod qweb_rendering_test;
pub mod qweb_views_test;
pub mod report_rendering_test;
pub mod sequence_test;
pub mod settings_test;
mod support;
pub mod technical_test;
pub mod user_settings_test;
pub mod users_test;
