//! The `base` module: companies, contacts and the system models that every
//! Crisol database needs (installed modules, external identifiers, views).

pub mod jobs;
pub mod migrations;
pub mod models;
pub mod services;

mod base_module;

pub use base_module::BaseModule;
