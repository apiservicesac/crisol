use crisol_core::AggregateFunction;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{AggregateTrigger, Environment, OrmError};

/// Refreshes the aggregate fields of many parents with one set-based UPDATE.
pub(crate) struct AggregateRefresher;

impl AggregateRefresher {
    /// Refreshes several aggregates of the same parent and relation at once.
    pub(crate) async fn refresh(
        environment: &mut Environment,
        triggers: &[&AggregateTrigger],
        parent_ids: &[i64],
    ) -> Result<(), OrmError> {
        let Some(first) = triggers.first() else {
            return Ok(());
        };
        if parent_ids.is_empty() {
            return Ok(());
        }
        let registry = environment.registry().clone();
        let parent = registry.model(&first.parent_model)?;
        let child = registry.model(&first.child_model)?;
        let inverse = SqlIdentifier::quote(&first.inverse_field)?;
        let mut assignments = Vec::with_capacity(triggers.len());
        let mut selected = Vec::with_capacity(triggers.len());
        for trigger in triggers {
            let field = SqlIdentifier::quote(&trigger.parent_field)?;
            let measured = match &trigger.target_field {
                Some(target) => format!("c.{}", SqlIdentifier::quote(target)?),
                None => "c.\"id\"".to_owned(),
            };
            let aggregate = format!("{}({measured})", trigger.function.sql());
            let value = match trigger.function {
                AggregateFunction::Sum | AggregateFunction::Count => {
                    format!("COALESCE({aggregate}, 0)")
                }
                AggregateFunction::Min | AggregateFunction::Max => aggregate,
            };
            selected.push(format!("{value} AS {field}"));
            assignments.push(format!("{field} = s.{field}"));
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(parent_ids);
        let sql = format!(
            "UPDATE {} p SET {} FROM (SELECT ids.\"id\", {} FROM unnest({placeholder}) AS ids(\"id\") \
             LEFT JOIN {} c ON c.{inverse} = ids.\"id\" GROUP BY ids.\"id\") s WHERE p.\"id\" = s.\"id\"",
            SqlIdentifier::quote(&parent.table)?,
            assignments.join(", "),
            selected.join(", "),
            SqlIdentifier::quote(&child.table)?,
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}
