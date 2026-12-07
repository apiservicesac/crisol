use chrono::Utc;
use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{PermissionSubject, SecurityError, UserContext};

/// Loads the permission subject of a user in one query: groups through
/// `implied_ids` and the permission generation.
pub struct SubjectLoader;

impl SubjectLoader {
    pub async fn load(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<PermissionSubject, SecurityError> {
        let today = Utc::now().date_naive();
        let mut parameters = SqlParameters::new();
        let user_id = parameters.push_value(&FieldKind::Integer, &Value::Integer(user.user_id))?;
        let sql = format!(
            "WITH RECURSIVE granted(id) AS ( \
                 SELECT \"gid\" FROM \"res_groups_users_rel\" WHERE \"uid\" = {user_id} \
                 UNION SELECT i.\"hid\" FROM \"res_groups_implied_rel\" i JOIN granted g ON i.\"gid\" = g.id) \
             SELECT ARRAY(SELECT id FROM granted ORDER BY id), \
                    COALESCE((SELECT max(\"generation\") FROM \"crisol_permission_state\"), 0), \
                    (SELECT \"partner_id\" FROM \"res_users\" WHERE \"id\" = {user_id})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or(SecurityError::NotAuthenticated)?;
        Ok(PermissionSubject {
            user_id: user.user_id,
            partner_id: row.try_get(2)?,
            company_id: user.company_id,
            company_ids: user.company_ids.clone(),
            group_ids: row.try_get(0)?,
            language: user.language.clone(),
            today,
            generation: row.try_get(1)?,
        })
    }
}
