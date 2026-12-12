use std::time::SystemTime;

use crisol_core::BoxFuture;

use crate::OrmError;

pub trait AttachmentStore: Send + Sync {
    fn store<'a>(&'a self, content: &'a [u8]) -> BoxFuture<'a, Result<String, OrmError>>;

    fn load<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<Vec<u8>, OrmError>>;

    fn references(&self) -> BoxFuture<'_, Result<Vec<(String, SystemTime)>, OrmError>>;

    fn remove<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<(), OrmError>>;
}
