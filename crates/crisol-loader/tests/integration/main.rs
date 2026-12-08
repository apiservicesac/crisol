//! Every integration test of the crate in one binary, so they all run in
//! parallel. Modules are public, as each test file was a crate root before.

pub mod data_translation_test;
pub mod identifier_rename_test;
pub mod module_installer_test;
pub mod module_migration_test;
pub mod module_update_test;
pub mod odoo_permission_import_test;
pub mod po_property_test;
pub mod reflection_cleanup_test;
pub mod translation_import_test;
pub mod translation_test;
pub mod window_action_path_test;
