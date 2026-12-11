use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum PdfEngineChoice {
    /// Paper Muncher, run as a sandboxed process.
    PaperMuncher,
    /// None: reports print as HTML only.
    None,
}
