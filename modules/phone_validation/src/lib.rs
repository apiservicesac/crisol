//! The `phone_validation` module: phone numbers parsed, validated and formatted per country.

pub mod models;
pub mod services;

mod phone_validation_module;

pub use phone_validation_module::PhoneValidationModule;
