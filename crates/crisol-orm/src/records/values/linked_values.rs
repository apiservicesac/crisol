use std::collections::{BTreeSet, HashMap};

use crisol_core::{FieldPath, FieldValues, Value};

use crate::records::ReadExecutor;
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct LinkedValues {
    link: String,
    values: HashMap<i64, Value>,
}

impl LinkedValues {
    pub(crate) fn targets<'a>(
        rows: impl IntoIterator<Item = &'a FieldValues>,
        link: &str,
    ) -> Vec<i64> {
        rows.into_iter()
            .filter_map(|row| row.get(link).and_then(Value::as_integer))
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .collect()
    }

    pub(crate) async fn read(
        environment: &mut Environment,
        comodel: &str,
        rows: &[FieldValues],
        link: &str,
        path: &FieldPath,
    ) -> Result<Self, OrmError> {
        let targets = Self::targets(rows, link);
        let values = ReadExecutor::read_dependencies(environment, comodel, &targets, [path])
            .await?
            .into_iter()
            .filter_map(|record| {
                let id = record.get(ModelSchema::ID).and_then(Value::as_integer)?;
                Some((
                    id,
                    record.get(path.as_str()).cloned().unwrap_or(Value::Null),
                ))
            })
            .collect();
        Ok(Self {
            link: link.to_owned(),
            values,
        })
    }

    pub(crate) fn of(&self, row: &FieldValues) -> Value {
        row.get(&self.link)
            .and_then(Value::as_integer)
            .and_then(|id| self.values.get(&id))
            .cloned()
            .unwrap_or(Value::Null)
    }
}
