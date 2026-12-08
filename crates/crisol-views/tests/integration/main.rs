//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod arch_terms_test;
pub mod data_file_parser_test;
pub mod view_expression_test;
pub mod view_inheritance_test;
pub mod view_resolver_test;
pub mod xml_document_test;
pub mod xml_element_test;
pub mod xml_property_test;
pub mod xpath_expression_test;
