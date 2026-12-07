//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod image_processor_test;
pub mod mime_sniffer_test;
