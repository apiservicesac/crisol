//! The `mail` module: messages, followers, activities and outgoing emails.

pub mod jobs;
pub mod models;
pub mod services;

mod mail_module;

pub use mail_module::MailModule;
