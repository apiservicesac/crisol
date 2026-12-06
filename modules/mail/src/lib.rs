//! The `mail` module: messages, notes, followers, activities and outgoing
//! emails (Odoo's `mail` without Discuss channels), see `docs/11-messaging.md`.

pub mod jobs;
pub mod models;
pub mod services;

mod mail_module;

pub use mail_module::MailModule;
