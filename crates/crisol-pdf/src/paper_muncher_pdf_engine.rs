use std::path::{Path, PathBuf};
use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{PdfDocument, PdfEngine};
use crisol_orm::OrmError;
use tokio::sync::Semaphore;

use crate::PaperMuncherSession;

pub struct PaperMuncherPdfEngine {
    binary: PathBuf,
    timeout: Duration,
    processes: Semaphore,
}

impl PaperMuncherPdfEngine {
    pub const NAME: &'static str = "paper-muncher";
    pub const TIMEOUT: Duration = Duration::from_secs(120);
    pub(crate) const MAX_PDF_BYTES: usize = 256 * 1024 * 1024;

    pub fn new(binary: PathBuf) -> Self {
        let processors = std::thread::available_parallelism().map_or(1, |count| count.get());
        Self {
            binary,
            timeout: Self::TIMEOUT,
            processes: Semaphore::new(processors),
        }
    }

    pub fn binary(&self) -> &Path {
        &self.binary
    }
}

impl PdfEngine for PaperMuncherPdfEngine {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn render<'a>(&'a self, document: &'a PdfDocument) -> BoxFuture<'a, Result<Vec<u8>, OrmError>> {
        Box::pin(async move {
            let _permit = self
                .processes
                .acquire()
                .await
                .map_err(|error| OrmError::Pdf(error.to_string()))?;
            let session = PaperMuncherSession::new(document, Self::MAX_PDF_BYTES);
            tokio::time::timeout(self.timeout, session.print(&self.binary))
                .await
                .map_err(|_| {
                    OrmError::Pdf(format!(
                        "the PDF engine took more than {} seconds",
                        self.timeout.as_secs()
                    ))
                })?
        })
    }
}
