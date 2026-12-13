//! The `base` module: companies, contacts and the system models every database needs.

pub mod jobs;
pub mod migrations;
pub mod models;
pub mod routes;
pub mod services;

mod base_module;

pub use base_module::BaseModule;
