//! PDF engines for Crisol's reports. `ChromiumPdfEngine` drives a headless
//! Chromium (the `crisol-pdf` service, `chrome-headless-shell`) over the
//! DevTools protocol.

mod chromium_connection;
pub mod chromium_pdf_engine;
pub mod chromium_print_settings;
mod tls_provider;

use chromium_connection::ChromiumConnection;
pub use chromium_pdf_engine::ChromiumPdfEngine;
pub use chromium_print_settings::ChromiumPrintSettings;
use tls_provider::TlsProvider;
