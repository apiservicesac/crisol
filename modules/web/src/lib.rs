//! The `web` module: the QWeb layouts of printed documents
//! (`web.external_layout` and its designs), `report.layout`, the
//! Configure Document Layout wizard (`base.document.layout`) and the
//! users' color scheme (`res.users.settings.color_scheme`) and the company's
//! name and logo for the sign-in pages (`GET /web/company_brand`).

pub mod models;
pub mod routes;
pub mod services;

mod web_module;

pub use web_module::WebModule;
