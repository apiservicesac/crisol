//! The `sms` module: text messages to contacts and records through a
//! gateway the administrator configures (Odoo's `sms` without IAP), queued
//! and sent by a scheduled action, logged in the chatter.

pub mod jobs;
pub mod models;
pub mod services;

mod sms_module;

pub use sms_module::SmsModule;
