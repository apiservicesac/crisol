use std::collections::HashMap;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, FieldAccess, FieldAccessLevel};
use sqlx::Row;

use crate::{PermissionSubject, SecurityError, SecuritySchema};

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
        let field_access = SqlIdentifier::quote(SecuritySchema::FIELD_ACCESS)?;
        let sql = format!(
            "SELECT f.\"field\", f.\"level\", \
                    CASE WHEN f.\"user_id\" IS NOT NULL THEN 2 WHEN f.\"group_id\" IS NOT NULL THEN 1 ELSE 0 END \
             FROM {field_access} f \
             WHERE f.\"active\" AND f.\"model\" = {model_parameter} \
               AND ((f.\"group_id\" IS NULL AND f.\"user_id\" IS NULL) \
                    OR f.\"group_id\" = ANY({groups}) OR f.\"user_id\" = {user})"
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
