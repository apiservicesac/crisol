//! The `web` module: the QWeb layouts of printed documents
//! (`web.external_layout` and its designs), `report.layout` and the
//! Configure Document Layout wizard (`base.document.layout`).

pub mod models;
pub mod services;

mod web_module;

pub use web_module::WebModule;
