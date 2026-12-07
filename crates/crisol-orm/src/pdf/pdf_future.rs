use std::future::Future;
use std::pin::Pin;

use crate::OrmError;

/// The future returned by a PDF engine.
pub type PdfFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, OrmError>> + Send + 'a>>;
