/// Precomputed link from a field to a stored related field that copies it:
/// when `watched_field` of `watched_model` changes, `field` of `model` is
/// refreshed with one UPDATE for the records that reach the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelatedTrigger {
    pub watched_model: String,
    pub watched_field: String,
    /// The model holding the stored related field.
    pub model: String,
    pub field: String,
    /// Position of `watched_field` in the related path (0: the link itself).
    pub hop: usize,
}
