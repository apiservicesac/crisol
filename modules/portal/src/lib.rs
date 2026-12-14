//! The `portal` module: portal access for contacts, shared documents and the portal user's account.

pub mod models;
pub mod routes;
pub mod services;

mod portal_module;

pub use portal_module::PortalModule;
