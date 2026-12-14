//! The `base_import` module: CSV and Excel files imported into any model.

pub mod models;
pub mod services;

mod base_import_module;

pub use base_import_module::BaseImportModule;
