//! The `digest` module: periodic KPI emails and tips.

pub mod jobs;
pub mod models;
pub mod routes;
pub mod services;

mod digest_module;

pub use digest_module::DigestModule;
