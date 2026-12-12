use std::sync::Arc;

use chrono::Utc;
use crisol_core::ExternalIdentifier;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ExternalIdentifierRecord};
use sqlx::Row;

use crate::{
    GroupClosure, PermissionState, PermissionSubject, SecurityError, SecuritySchema, Session,
    SessionToken, UserContext, UserContextLoader,
};

pub struct SessionLoader;

impl SessionLoader {
    pub async fn load(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<PermissionSubject, SecurityError> {
        let mut parameters = SqlParameters::new();
        let digest = parameters.push_text(&token.digest());
        let group_model = parameters.push_text(UserContextLoader::GROUP_MODEL);
        let granted = GroupClosure::granted_to("SELECT \"user_id\" FROM session")?;
        let user_companies = SqlIdentifier::quote(SecuritySchema::USER_COMPANIES)?;
        let users = SqlIdentifier::quote(SecuritySchema::USERS)?;
        let partners = SqlIdentifier::quote(SecuritySchema::PARTNERS)?;
        let sessions = SqlIdentifier::quote(Session::TABLE)?;
        let permission_state = SqlIdentifier::quote(PermissionState::TABLE)?;
        let external_identifiers = SqlIdentifier::quote(ExternalIdentifierRecord::TABLE)?;
        let sql = format!(
            "WITH RECURSIVE session AS ( \
                 SELECT s.\"id\", s.\"user_id\" FROM {sessions} s \
                 WHERE s.\"token_hash\" = {digest} AND s.\"expires_at\" > now() \
                   AND s.\"second_factor_pending\" IS NOT TRUE \
                 LIMIT 1), \
             {granted}, \
             identified AS ( \
                 SELECT d.\"id\", d.\"res_id\" AS \"group_id\", d.\"module\", d.\"name\" \
                 FROM {external_identifiers} d JOIN granted ON d.\"res_id\" = granted.\"id\" \
                 WHERE d.\"model\" = {group_model}) \
             SELECT session.\"id\", u.\"id\", u.\"login\", p.\"name\", p.\"lang\", p.\"tz\", \
                    u.\"company_id\", u.\"partner_id\", \
                    ARRAY(SELECT c.\"company_id\" FROM {user_companies} c \
                          WHERE c.\"user_id\" = u.\"id\" ORDER BY c.\"company_id\"), \
                    ARRAY(SELECT id FROM granted ORDER BY id), \
                    ARRAY(SELECT \"module\" FROM identified ORDER BY \"group_id\", \"id\"), \
                    ARRAY(SELECT \"name\" FROM identified ORDER BY \"group_id\", \"id\"), \
                    COALESCE((SELECT max(\"generation\") FROM {permission_state}), 0) \
             FROM session JOIN {users} u ON u.\"id\" = session.\"user_id\" AND u.\"active\" \
             JOIN {partners} p ON p.\"id\" = u.\"partner_id\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or(SecurityError::NotAuthenticated)?;
        let (company_id, company_ids) =
            UserContext::settled_companies(row.try_get(6)?, row.try_get(8)?);
        let user = UserContext {
            user_id: row.try_get(1)?,
            name: row.try_get::<Option<String>, _>(3)?.unwrap_or_default(),
            login: row.try_get(2)?,
            language: row
                .try_get::<Option<String>, _>(4)?
                .filter(|language| !language.is_empty())
                .unwrap_or_else(|| UserContextLoader::DEFAULT_LANGUAGE.to_owned()),
            timezone: row
                .try_get::<Option<String>, _>(5)?
                .filter(|timezone| !timezone.is_empty()),
            session_id: Some(row.try_get(0)?),
            company_id,
            company_ids,
            group_ids: row.try_get(9)?,
            group_xml_ids: row
                .try_get::<Vec<String>, _>(10)?
                .into_iter()
                .zip(row.try_get::<Vec<String>, _>(11)?)
                .map(|(module, name)| ExternalIdentifier::new(module, name))
                .collect(),
        };
        Ok(PermissionSubject {
            user: Arc::new(user),
            partner_id: row.try_get(7)?,
            today: Utc::now().date_naive(),
            generation: row.try_get(12)?,
        })
    }
}
