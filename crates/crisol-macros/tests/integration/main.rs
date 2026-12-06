//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod extension_definition_test;
pub mod methods_database_test;
pub mod model_definition_test;
pub mod orm_options_test;
mod support;
pub mod typed_values_test;
