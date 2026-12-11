use crisol_core::BoxFuture;

use super::PdfDocument;
use crate::OrmError;

pub trait PdfEngine: Send + Sync {
    fn name(&self) -> &str;

    fn render<'a>(&'a self, document: &'a PdfDocument) -> BoxFuture<'a, Result<Vec<u8>, OrmError>>;
}
