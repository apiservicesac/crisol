//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod access_policy_test;
pub mod access_test;
pub mod binary_field_test;
pub mod computation_order_test;
pub mod computation_test;
pub mod computed_field_test;
pub mod constraint_test;
pub mod default_test;
pub mod delegation_test;
pub mod domain_test;
pub mod group_test;
pub mod hierarchy_test;
pub mod html_field_test;
pub mod image_field_test;
pub mod image_processor_test;
pub mod inheritance_test;
pub mod job_handler_test;
pub mod method_computation_test;
pub mod mime_sniffer_test;
pub mod mixin_test;
pub mod properties_field_test;
pub mod record_name_test;
pub mod record_observer_test;
pub mod related_field_test;
pub mod schema_and_crud_test;
pub mod selection_method_test;
pub mod settings_parameters_test;
pub mod stored_related_test;
mod support;
pub mod transient_test;
pub mod translation_test;
