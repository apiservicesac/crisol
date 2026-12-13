#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelatedTrigger {
    pub watched_model: String,
    pub watched_field: String,
    pub model: String,
    pub field: String,
    pub hop: usize,
}
