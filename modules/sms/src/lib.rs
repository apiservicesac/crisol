//! The `sms` module: text messages through a configured gateway.

pub mod jobs;
pub mod models;
pub mod services;

mod sms_module;

pub use sms_module::SmsModule;
