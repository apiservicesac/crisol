//! The `bus` module: real-time notifications to the open browsers.

pub mod jobs;
pub mod models;
pub mod services;

mod bus_module;

pub use bus_module::BusModule;
