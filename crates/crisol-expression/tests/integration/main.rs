//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod expression_parser_test;
pub mod expression_property_test;
