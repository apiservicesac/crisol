use sqlx::Row;

use crate::sql::TableAlias;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError, RelatedTrigger};

pub(crate) struct RelatedRefresher;

impl RelatedRefresher {
    pub(crate) const JOIN_ALIAS_PREFIX: &'static str = "j";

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
        let mut current_alias = TableAlias::SOURCE.to_owned();
        let mut filter_alias = current_alias.clone();
        for (depth, hop) in related.path.links().enumerate() {
            let link = current.field(hop)?;
            let Some(comodel) = link.kind.comodel() else {
                return Ok(Vec::new());
            };
            let target = registry.model(comodel)?;
            let alias = format!("{}{}", Self::JOIN_ALIAS_PREFIX, depth + 1);
            let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
            joins.push(format!(
                "LEFT JOIN {} {alias} ON {alias}.{id_column} = {}",
                SqlIdentifier::quote(&target.table)?,
                SqlIdentifier::qualified(&current_alias, hop)?
            ));
            if depth + 1 == trigger.hop {
                filter_alias = alias.clone();
            }
            current = target;
            current_alias = alias;
        }
        let column = SqlIdentifier::quote(&field.name)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(changed_ids);
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "UPDATE {table} t SET {column} = v.value FROM (SELECT {source}.{id_column}, {value} AS value \
             FROM {table} {source} {joins} WHERE {filter} = ANY({placeholder})) v \
             WHERE t.{id_column} = v.{id_column} AND t.{column} IS DISTINCT FROM v.value RETURNING t.{id_column}",
            table = SqlIdentifier::quote(&schema.table)?,
            source = TableAlias::SOURCE,
            value = SqlIdentifier::qualified(&current_alias, related.path.last())?,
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
