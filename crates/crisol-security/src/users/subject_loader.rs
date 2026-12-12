use std::sync::Arc;

use chrono::Utc;
use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{
    GroupClosure, PermissionState, PermissionSubject, SecurityError, SecuritySchema, UserContext,
};

pub(crate) struct SubjectLoader;

impl SubjectLoader {
    pub(crate) async fn load(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<PermissionSubject, SecurityError> {
        let today = Utc::now().date_naive();
        let mut parameters = SqlParameters::new();
        let user_id = parameters.push_value(&FieldKind::Integer, &Value::Integer(user.user_id))?;
        let granted = GroupClosure::granted_to(&user_id)?;
        let users = SqlIdentifier::quote(SecuritySchema::USERS)?;
        let permission_state = SqlIdentifier::quote(PermissionState::TABLE)?;
        // Groups and generation come from one statement: the cache would keep older groups under a newer generation.
        let sql = format!(
            "WITH RECURSIVE {granted} \
             SELECT ARRAY(SELECT \"id\" FROM granted ORDER BY \"id\"), \
                    COALESCE((SELECT max(\"generation\") FROM {permission_state}), 0), \
                    (SELECT \"partner_id\" FROM {users} WHERE \"id\" = {user_id})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or(SecurityError::NotAuthenticated)?;
        Ok(PermissionSubject {
            user: Arc::new(UserContext {
                group_ids: row.try_get(0)?,
                ..user.clone()
            }),
            partner_id: row.try_get(2)?,
            today,
            generation: row.try_get(1)?,
        })
    }
}
