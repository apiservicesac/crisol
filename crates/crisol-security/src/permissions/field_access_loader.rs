use std::collections::HashMap;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, FieldAccess, FieldAccessLevel};
use sqlx::Row;

use crate::{FieldPermission, PermissionSubject, SecurityError};

pub(crate) struct FieldAccessLoader;

impl FieldAccessLoader {
    pub(crate) async fn load(
        environment: &mut Environment,
        model: &str,
        subject: &PermissionSubject,
    ) -> Result<FieldAccess, SecurityError> {
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let groups = parameters.push_ids(&subject.user.group_ids);
        let user =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user.user_id))?;
        let field_access = SqlIdentifier::quote(FieldPermission::TABLE)?;
        let [
            field_column,
            level_column,
            user_id_column,
            group_id_column,
            active_column,
            model_column,
        ] = SqlIdentifier::quote_all([
            FieldPermission::FIELD_FIELD,
            FieldPermission::FIELD_LEVEL,
            FieldPermission::USER_ID,
            FieldPermission::GROUP_ID,
            FieldPermission::FIELD_ACTIVE,
            FieldPermission::FIELD_MODEL,
        ])?;
        let sql = format!(
            "SELECT f.{field_column}, f.{level_column}, \
                    CASE WHEN f.{user_id_column} IS NOT NULL THEN 2 WHEN f.{group_id_column} IS NOT NULL THEN 1 ELSE 0 END \
             FROM {field_access} f \
             WHERE f.{active_column} AND f.{model_column} = {model_parameter} \
               AND ((f.{group_id_column} IS NULL AND f.{user_id_column} IS NULL) \
                    OR f.{group_id_column} = ANY({groups}) OR f.{user_id_column} = {user})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut entries = Vec::with_capacity(rows.len());
        for row in &rows {
            let level: String = row.try_get(1)?;
            let Some(level) = FieldAccessLevel::parse(&level) else {
                continue;
            };
            entries.push((
                row.try_get::<String, _>(0)?,
                level,
                row.try_get::<i32, _>(2)?,
            ));
        }
        Ok(FieldAccess::new(model, Self::resolve(entries)))
    }

    pub(crate) fn resolve(
        entries: Vec<(String, FieldAccessLevel, i32)>,
    ) -> HashMap<String, FieldAccessLevel> {
        let mut best: HashMap<String, (i32, FieldAccessLevel)> = HashMap::new();
        for (field, level, specificity) in entries {
            let entry = best.entry(field).or_insert((specificity, level));
            if specificity > entry.0 || (specificity == entry.0 && level > entry.1) {
                *entry = (specificity, level);
            }
        }
        best.into_iter()
            .map(|(field, (_, level))| (field, level))
            .collect()
    }
}
