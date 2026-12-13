use crisol_core::{FieldKind, FieldValues, Value};
use crisol_orm::{Environment, OrmError};

use super::ReflectedFieldName;

pub(crate) struct RecordLink;

impl RecordLink {
    pub(crate) async fn attach(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
        created: i64,
    ) -> Result<(), OrmError> {
        let Some(field_name) =
            ReflectedFieldName::of(environment, action.get("link_field_id")).await?
        else {
            return Ok(());
        };
        if ids.is_empty() {
            return Ok(());
        }
        let registry = environment.registry().clone();
        let field = registry.model(model)?.field(&field_name)?;
        match &field.kind {
            FieldKind::Many2one { .. } => {
                environment
                    .browse(model, ids.to_vec())
                    .write(environment, FieldValues::new().with(&field_name, created))
                    .await
            }
            FieldKind::Many2many { .. } => {
                for row in environment
                    .browse(model, ids.to_vec())
                    .read(environment, &[&field_name])
                    .await?
                {
                    let id = row
                        .get("id")
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    let mut linked = match row.get(&field_name) {
                        Some(Value::Ids(linked)) => linked.clone(),
                        _ => Vec::new(),
                    };
                    if !linked.contains(&created) {
                        linked.push(created);
                    }
                    environment
                        .browse(model, vec![id])
                        .write(
                            environment,
                            FieldValues::new().with(&field_name, Value::Ids(linked)),
                        )
                        .await?;
                }
                Ok(())
            }
            FieldKind::One2many { comodel, inverse } => {
                environment
                    .browse(comodel, vec![created])
                    .write(environment, FieldValues::new().with(inverse, ids[0]))
                    .await
            }
            _ => Ok(()),
        }
    }
}
