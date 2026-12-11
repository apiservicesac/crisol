//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod code_term_coverage_test;
pub mod module_literal_guard_test;
pub mod module_manifest_test;
pub mod openapi_coverage_test;
mod support;
