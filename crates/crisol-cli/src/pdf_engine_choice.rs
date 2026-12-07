use clap::ValueEnum;

/// The PDF engine `crisol serve` prints reports with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum PdfEngineChoice {
    /// Paper Muncher, Odoo's own engine, run as a sandboxed process.
    PaperMuncher,
    /// None: reports print as HTML only.
    None,
}
