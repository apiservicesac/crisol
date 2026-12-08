//! The `auth_totp_mail` module: two-factor authentication by email for the
//! users a policy requires it of, the emails telling users their second
//! factor changed, and the invitation to use one (Odoo's `auth_totp_mail`).

pub mod models;
pub mod routes;
pub mod services;

mod auth_totp_mail_module;

pub use auth_totp_mail_module::AuthTotpMailModule;
