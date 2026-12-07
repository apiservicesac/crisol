use std::time::SystemTime;

use crisol_core::BoxFuture;

use crate::OrmError;

/// Where binary and image contents live, addressed by their SHA-256
/// (`ContentHash`): the database column only keeps that reference. Equal
/// contents are stored once. Disk today (`DiskAttachmentStore`), S3 later.
pub trait AttachmentStore: Send + Sync {
    /// Stores the content (if it is not there yet) and returns its reference.
    fn store<'a>(&'a self, content: &'a [u8]) -> BoxFuture<'a, Result<String, OrmError>>;

    /// Loads the content of a reference returned by `store`.
    fn load<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<Vec<u8>, OrmError>>;

    /// Every stored reference with the time it was last written, for the
    /// garbage collector.
    fn references(&self) -> BoxFuture<'_, Result<Vec<(String, SystemTime)>, OrmError>>;

    /// Deletes a content; nothing happens when it is not there.
    fn remove<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<(), OrmError>>;
}
