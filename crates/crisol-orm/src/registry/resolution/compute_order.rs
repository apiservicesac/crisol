use crisol_core::{CrisolError, FieldComputation, FieldDefinition};

pub(crate) struct ComputeOrder;

impl ComputeOrder {
    pub(crate) fn sort<'a>(
        fields: impl IntoIterator<Item = &'a FieldDefinition>,
    ) -> Vec<&'a FieldDefinition> {
        let mut pending: Vec<&FieldDefinition> = fields.into_iter().collect();
        let mut ordered = Vec::with_capacity(pending.len());
        while !pending.is_empty() {
            let position = Self::ready(&pending).unwrap_or(0);
            ordered.push(pending.remove(position));
        }
        ordered
    }

    pub(crate) fn check<'a>(
        model: &str,
        fields: impl IntoIterator<Item = &'a FieldDefinition>,
    ) -> Result<(), CrisolError> {
        let mut pending: Vec<&FieldDefinition> = fields.into_iter().collect();
        while !pending.is_empty() {
            let Some(position) = Self::ready(&pending) else {
                let names: Vec<&str> = pending.iter().map(|field| field.name.as_str()).collect();
                return Err(CrisolError::InvalidDefinition(format!(
                    "{model}: the computed fields {} depend on each other in a cycle",
                    names.join(", ")
                )));
            };
            pending.remove(position);
        }
        Ok(())
    }

    fn ready(pending: &[&FieldDefinition]) -> Option<usize> {
        pending.iter().position(|field| {
            let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation else {
                return true;
            };
            !depends.iter().any(|depend| {
                pending
                    .iter()
                    .any(|other| other.name == depend.as_str() && other.name != field.name)
            })
        })
    }
}
