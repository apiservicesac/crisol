//! The `l10n_pe` module: what Peru adds to the global `base` module (INEI
//! ubigeo codes of the departments, Spanish (Peru), the Peruvian sol, and
//! contacts filled from SUNAT/RENIEC through the company's query service).

pub mod models;
pub mod services;

mod l10n_pe_module;

pub use l10n_pe_module::L10nPeModule;
