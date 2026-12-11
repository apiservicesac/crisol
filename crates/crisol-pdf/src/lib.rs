//! The PDF engine of Crisol's reports: `PaperMuncherPdfEngine` runs Paper
//! Muncher, Odoo's own HTML to PDF engine, as a sandboxed process per
//! document.

pub mod paper_muncher_arguments;
pub mod paper_muncher_binary;
pub mod paper_muncher_pdf_engine;
pub mod paper_muncher_session;
pub mod pipe_request;

pub use paper_muncher_arguments::PaperMuncherArguments;
pub use paper_muncher_binary::PaperMuncherBinary;
pub use paper_muncher_pdf_engine::PaperMuncherPdfEngine;
pub(crate) use paper_muncher_session::PaperMuncherSession;
pub use pipe_request::PipeRequest;
