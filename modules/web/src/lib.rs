//! The `web` module: the QWeb layouts of printed documents
//! (`web.external_layout` and its designs), `report.layout`, the
//! Configure Document Layout wizard (`base.document.layout`) and the
//! users' color scheme (`res.users.settings.color_scheme`).

pub mod models;
pub mod services;

mod web_module;

pub use web_module::WebModule;
