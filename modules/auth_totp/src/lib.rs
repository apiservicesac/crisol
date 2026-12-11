//! The `auth_totp` module: two-factor authentication with an authenticator app.

pub mod models;
pub mod routes;
pub mod services;

mod auth_totp_module;

pub use auth_totp_module::AuthTotpModule;
