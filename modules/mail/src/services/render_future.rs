use std::future::Future;
use std::pin::Pin;

use crisol_orm::OrmError;

/// The future of a template rendering.
pub type RenderFuture<'a> = Pin<Box<dyn Future<Output = Result<String, OrmError>> + Send + 'a>>;
