//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod authentication_test;
pub mod permission_engine_test;
pub mod permission_negative_test;
pub mod security_schema_test;
pub mod security_types_test;
mod support;
