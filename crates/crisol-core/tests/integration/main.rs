//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod domain_parser_property_test;
pub mod domain_parser_test;
pub mod module_graph_test;
