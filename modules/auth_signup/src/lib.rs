//! The `auth_signup` module: invitation and password reset emails with a signup link.

pub mod models;
pub mod routes;
pub mod services;

mod auth_signup_module;

pub use auth_signup_module::AuthSignupModule;
