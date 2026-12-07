use sqlx::Row;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, OrmError, RelatedTrigger};

/// Refreshes a stored related field with one set-based UPDATE that follows
/// its path with joins, for the records reaching the changed ids at the
/// trigger's hop. Only rows whose value really changes are written.
pub(crate) struct RelatedRefresher;

impl RelatedRefresher {
    pub(crate) const SOURCE_ALIAS: &'static str = "c";
    pub(crate) const JOIN_ALIAS_PREFIX: &'static str = "j";

    /// Returns the ids of the records whose value changed.
    pub(crate) async fn refresh(
        environment: &mut Environment,
        trigger: &RelatedTrigger,
        changed_ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if changed_ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(&trigger.model)?;
        let field = schema.field(&trigger.field)?;
        let Some(related) = &field.related else {
            return Ok(Vec::new());
        };
        let mut joins = Vec::new();
        let mut current = schema;
        let mut current_alias = Self::SOURCE_ALIAS.to_owned();
        let mut filter_alias = current_alias.clone();
        for (depth, hop) in related.path[..related.path.len() - 1].iter().enumerate() {
            let link = current.field(hop)?;
            let Some(comodel) = link.kind.comodel() else {
                return Ok(Vec::new());
            };
            let target = registry.model(comodel)?;
            let alias = format!("{}{}", Self::JOIN_ALIAS_PREFIX, depth + 1);
            joins.push(format!(
                "LEFT JOIN {} {alias} ON {alias}.\"id\" = {}",
                SqlIdentifier::quote(&target.table)?,
                SqlIdentifier::qualified(&current_alias, hop)?
            ));
            if depth + 1 == trigger.hop {
                filter_alias = alias.clone();
            }
            current = target;
            current_alias = alias;
        }
        let last = related.path.last().map_or("", String::as_str);
        let column = SqlIdentifier::quote(&field.name)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(changed_ids);
        let sql = format!(
            "UPDATE {table} t SET {column} = v.value FROM (SELECT {source}.\"id\", {value} AS value \
             FROM {table} {source} {joins} WHERE {filter} = ANY({placeholder})) v \
             WHERE t.\"id\" = v.\"id\" AND t.{column} IS DISTINCT FROM v.value RETURNING t.\"id\"",
            table = SqlIdentifier::quote(&schema.table)?,
            source = Self::SOURCE_ALIAS,
            value = SqlIdentifier::qualified(&current_alias, last)?,
            joins = joins.join(" "),
            filter = SqlIdentifier::qualified(&filter_alias, "id")?,
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }
}
