//! The `phone_validation` module: phone numbers parsed, validated and
//! formatted per country (Odoo's `phone_validation`, without the phone
//! blacklist), and the `mail.thread.phone` mixin of contacts.

pub mod models;
pub mod services;

mod phone_validation_module;

pub use phone_validation_module::PhoneValidationModule;
