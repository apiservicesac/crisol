use crisol_core::AggregateFunction;

/// Precomputed link from a child model to an aggregate field of its parent:
/// when children change, the parent's field is refreshed with one UPDATE.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AggregateTrigger {
    pub parent_model: String,
    pub parent_field: String,
    pub child_model: String,
    /// Many2one on the child pointing to the parent.
    pub inverse_field: String,
    pub function: AggregateFunction,
    pub target_field: Option<String>,
}

impl AggregateTrigger {
    /// Whether a change to these child fields affects the aggregate.
    pub(crate) fn is_affected_by<'a>(
        &self,
        changed_fields: impl IntoIterator<Item = &'a String>,
    ) -> bool {
        changed_fields
            .into_iter()
            .any(|field| field == &self.inverse_field || Some(field) == self.target_field.as_ref())
    }
}
