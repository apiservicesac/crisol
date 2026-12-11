use crisol_core::AggregateFunction;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AggregateTrigger {
    pub parent_model: String,
    pub parent_field: String,
    pub child_model: String,
    pub inverse_field: String,
    pub function: AggregateFunction,
    pub target_field: Option<String>,
}

impl AggregateTrigger {
    pub(crate) fn is_affected_by<'a>(
        &self,
        changed_fields: impl IntoIterator<Item = &'a String>,
    ) -> bool {
        changed_fields
            .into_iter()
            .any(|field| field == &self.inverse_field || Some(field) == self.target_field.as_ref())
    }
}
