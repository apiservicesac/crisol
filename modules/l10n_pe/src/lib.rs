//! The `l10n_pe` module: what Peru adds to the global `base` module (INEI
//! ubigeo codes of the departments, Spanish (Peru), the Peruvian sol, and
//! contacts filled from SUNAT/RENIEC through the company's query service).

pub mod models;
pub mod services;

mod peru_localization_module;

pub use peru_localization_module::PeruLocalizationModule;
