use std::future::Future;
use std::pin::Pin;

use crate::QwebError;

/// What the engine and its `QwebContext` answer asynchronously.
pub type QwebFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, QwebError>> + Send + 'a>>;
