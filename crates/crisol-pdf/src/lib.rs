//! PDF engines for Crisol's reports. `ChromiumPdfEngine` drives a headless
//! Chromium (the `crisol-pdf` service, `chrome-headless-shell`) over the
//! DevTools protocol; `PaperMuncherPdfEngine` runs Paper Muncher, Odoo's
//! own engine, as a sandboxed process per document.

mod chromium_connection;
pub mod chromium_pdf_engine;
pub mod chromium_print_settings;
pub mod paper_muncher_arguments;
pub mod paper_muncher_binary;
pub mod paper_muncher_pdf_engine;
pub mod paper_muncher_session;
pub mod pipe_request;
mod tls_provider;

use chromium_connection::ChromiumConnection;
pub use chromium_pdf_engine::ChromiumPdfEngine;
pub use chromium_print_settings::ChromiumPrintSettings;
pub use paper_muncher_arguments::PaperMuncherArguments;
pub use paper_muncher_binary::PaperMuncherBinary;
pub use paper_muncher_pdf_engine::PaperMuncherPdfEngine;
pub use paper_muncher_session::PaperMuncherSession;
pub use pipe_request::PipeRequest;
use tls_provider::TlsProvider;
