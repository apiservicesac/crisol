use crisol_core::{FieldKind, StoredDomain, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use sqlx::Row;

use crate::{
    GrantEffect, GrantRow, GrantScope, GrantedOperations, PermissionSubject, SecurityError,
    SecuritySchema,
};

pub struct GrantLoader;

impl GrantLoader {
    pub(crate) async fn for_subject(
        environment: &mut Environment,
        model: &str,
        subject: &PermissionSubject,
    ) -> Result<Vec<GrantRow>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let models = parameters.push_array(ColumnValues::Text(vec![
            Some(model.to_owned()),
            Some(GrantRow::EVERY_MODEL.to_owned()),
        ]));
        let groups = parameters.push_ids(&subject.user.group_ids);
        let user =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user.user_id))?;
        let filter = format!(
            "g.\"active\" AND g.\"model\" = ANY({models}) \
             AND ((g.\"group_id\" IS NULL AND g.\"user_id\" IS NULL) \
                  OR g.\"group_id\" = ANY({groups}) OR g.\"user_id\" = {user})"
        );
        Self::load(environment, &filter, parameters, &subject.user.language).await
    }

    pub(crate) async fn for_model(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<GrantRow>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let models = parameters.push_array(ColumnValues::Text(vec![
            Some(model.to_owned()),
            Some(GrantRow::EVERY_MODEL.to_owned()),
        ]));
        let filter = format!("g.\"active\" AND g.\"model\" = ANY({models})");
        let language = environment.context().language().to_owned();
        Self::load(environment, &filter, parameters, &language).await
    }

    pub async fn active_by_id(
        environment: &mut Environment,
        grant_id: i64,
    ) -> Result<Option<GrantRow>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let id = parameters.push_integer(grant_id);
        let filter = format!("g.\"active\" AND g.\"id\" = {id}");
        let language = environment.context().language().to_owned();
        Ok(Self::load(environment, &filter, parameters, &language)
            .await?
            .pop())
    }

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
            let name: String = row.try_get(1)?;
            let invalid = |error: SecurityError| GrantRow::invalid(&name, error);
            let effect: String = row.try_get(3)?;
            let operations: String = row.try_get(6)?;
            let scope: String = row.try_get(7)?;
            let domain: Option<String> = row.try_get(9)?;
            grants.push(GrantRow {
                id: row.try_get(0)?,
                model: row.try_get(2)?,
                effect: GrantEffect::parse(&effect).ok_or_else(|| {
                    GrantRow::invalid(&name, format!("unknown effect `{effect}`"))
                })?,
                group_id: row.try_get(4)?,
                user_id: row.try_get(5)?,
                operations: GrantedOperations::parse(&operations).map_err(invalid)?,
                scope: GrantScope::parse(&scope, row.try_get(8)?).map_err(invalid)?,
                domain: domain
                    .map(|domain| StoredDomain::parse(&domain))
                    .transpose()
                    .map_err(|error| GrantRow::invalid(&name, error))?,
                name,
            });
        }
        Ok(grants)
    }
}
