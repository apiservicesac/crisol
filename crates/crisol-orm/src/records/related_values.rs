use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldValues};

use crate::ModelSchema;

pub(crate) struct RelatedValues;

impl RelatedValues {
    pub(crate) fn split(
        schema: &ModelSchema,
        values: &mut FieldValues,
    ) -> Result<BTreeMap<String, FieldValues>, CrisolError> {
        let mut forwarded: BTreeMap<String, FieldValues> = BTreeMap::new();
        for field in schema.fields() {
            let Some(related) = &field.related else {
                continue;
            };
            let Some(value) = values.remove(&field.name) else {
                continue;
            };
            let (link, target) = related.write_target(&field.name).ok_or_else(|| {
                CrisolError::Validation(format!(
                    "`{}.{}` is related through `{}` and cannot be written",
                    schema.name,
                    field.name,
                    related.path.join(".")
                ))
            })?;
            forwarded
                .entry(link.to_owned())
                .or_default()
                .insert(&target, value);
        }
        Ok(forwarded)
    }
}
