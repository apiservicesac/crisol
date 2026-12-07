use super::{PdfDocument, PdfFuture};

/// Turns HTML documents into PDF (Odoo 20's `_run_pdf_engine`). Engines
/// are swappable: the server is given one (`--pdf-engine-url`), reports of
/// type `qweb-pdf` use it, and `qweb-pdf-<name>` reports ask for it by name.
pub trait PdfEngine: Send + Sync {
    /// The engine's name, as `qweb-pdf-<name>` report types write it.
    fn name(&self) -> &str;

    /// The PDF of one document.
    fn render<'a>(&'a self, document: &'a PdfDocument) -> PdfFuture<'a, Vec<u8>>;
}
