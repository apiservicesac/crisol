use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crisol_orm::{Environment, Operation};
use sqlx::Row;

use crate::{GrantRow, PermissionSubject, SecurityError, SecuritySchema};

/// Reads grants in one query.
pub struct GrantLoader;

impl GrantLoader {
    /// The active grants of a model (and of every model, `*`) that
    /// apply to the subject: theirs, their groups' and everyone's.
    pub async fn for_subject(
        environment: &mut Environment,
        model: &str,
        subject: &PermissionSubject,
    ) -> Result<Vec<GrantRow>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let models = parameters.push_array(ColumnValues::Text(vec![
            Some(model.to_owned()),
            Some(Operation::ALL.to_owned()),
        ]));
        let groups = parameters.push_ids(&subject.group_ids);
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user_id))?;
        let filter = format!(
            "g.\"active\" AND g.\"model\" = ANY({models}) \
             AND ((g.\"group_id\" IS NULL AND g.\"user_id\" IS NULL) \
                  OR g.\"group_id\" = ANY({groups}) OR g.\"user_id\" = {user})"
        );
        Self::load(environment, &filter, parameters, &subject.language).await
    }

    /// Every active grant of a model and of `*`, whoever it applies to.
    pub async fn for_model(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<GrantRow>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let models = parameters.push_array(ColumnValues::Text(vec![
            Some(model.to_owned()),
            Some(Operation::ALL.to_owned()),
        ]));
        let filter = format!("g.\"active\" AND g.\"model\" = ANY({models})");
        let language = environment.context().language().to_owned();
        Self::load(environment, &filter, parameters, &language).await
    }

    /// Every active grant.
    pub async fn active(environment: &mut Environment) -> Result<Vec<GrantRow>, SecurityError> {
        let language = environment.context().language().to_owned();
        Self::load(environment, "g.\"active\"", SqlParameters::new(), &language).await
    }

    /// The active grants created or written by the current transaction:
    /// their `write_date` is the transaction's `now()`.
    pub async fn changed(environment: &mut Environment) -> Result<Vec<GrantRow>, SecurityError> {
        let language = environment.context().language().to_owned();
        let filter = "g.\"active\" AND g.\"write_date\" = now()";
        Self::load(environment, filter, SqlParameters::new(), &language).await
    }

    async fn load(
        environment: &mut Environment,
        filter: &str,
        mut parameters: SqlParameters,
        language: &str,
    ) -> Result<Vec<GrantRow>, SecurityError> {
        let name = TranslatedText::expression("g.\"name\"", language, &mut parameters);
        let grants = SqlIdentifier::quote(SecuritySchema::GRANTS)?;
        let sql = format!(
            "SELECT g.\"id\", {name}, g.\"model\", g.\"effect\", g.\"group_id\", g.\"user_id\", \
                    g.\"operations\", g.\"scope\", g.\"related_field\", g.\"domain\" \
             FROM {grants} g WHERE {filter} ORDER BY g.\"id\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut grants = Vec::with_capacity(rows.len());
        for row in &rows {
            let operations: String = row.try_get(6)?;
            grants.push(GrantRow {
                id: row.try_get(0)?,
                name: row.try_get(1)?,
                model: row.try_get(2)?,
                effect: row.try_get(3)?,
                group_id: row.try_get(4)?,
                user_id: row.try_get(5)?,
                operations: GrantRow::split_operations(&operations),
                scope: row.try_get(7)?,
                related_field: row.try_get(8)?,
                domain: row.try_get(9)?,
            });
        }
        Ok(grants)
    }
}
