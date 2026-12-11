//! The `auth_totp_mail` module: two-factor authentication by email.

pub mod models;
pub mod routes;
pub mod services;

mod auth_totp_mail_module;

pub use auth_totp_mail_module::AuthTotpMailModule;
