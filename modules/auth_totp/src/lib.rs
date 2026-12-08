//! The `auth_totp` module: two-factor authentication with an authenticator
//! app (Odoo's `auth_totp`): TOTP codes (RFC 6238), the activation dialog
//! with its QR code, the login's second step and trusted browsers.

pub mod models;
pub mod routes;
pub mod services;

mod auth_totp_module;

pub use auth_totp_module::AuthTotpModule;
