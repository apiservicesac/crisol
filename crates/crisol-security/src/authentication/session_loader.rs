use chrono::Utc;
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{
    PermissionSubject, ResolvedSession, SecurityError, SecuritySchema, SessionToken, UserContext,
    UserContextLoader,
};

/// Resolves the session of a request in one statement: the live session
/// of the token, its active user with their contact's name, language and
/// timezone, their companies, the closure of their groups through
/// `implied_ids` with their external identifiers, and the permission
/// generation. Every request pays it, so it reads what the user context
/// and the permission subject need once, and nothing is cached: a
/// session logged out, a user archived or a group removed count on the
/// very next request.
pub struct SessionLoader;

impl SessionLoader {
    pub async fn load(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<ResolvedSession, SecurityError> {
        let mut parameters = SqlParameters::new();
        let digest = parameters.push_text(&token.digest());
        let user_groups = SqlIdentifier::quote(SecuritySchema::USER_GROUPS)?;
        let implied_groups = SqlIdentifier::quote(SecuritySchema::IMPLIED_GROUPS)?;
        let user_companies = SqlIdentifier::quote(SecuritySchema::USER_COMPANIES)?;
        let users = SqlIdentifier::quote(SecuritySchema::USERS)?;
        let partners = SqlIdentifier::quote(SecuritySchema::PARTNERS)?;
        let sessions = SqlIdentifier::quote(SecuritySchema::SESSIONS)?;
        let permission_state = SqlIdentifier::quote(SecuritySchema::PERMISSION_STATE)?;
        let external_identifiers = SqlIdentifier::quote(SecuritySchema::EXTERNAL_IDENTIFIERS)?;
        let sql = format!(
            "WITH RECURSIVE session AS ( \
                 SELECT s.\"id\", s.\"user_id\" FROM {sessions} s \
                 WHERE s.\"token_hash\" = {digest} AND s.\"expires_at\" > now() \
                   AND s.\"second_factor_pending\" IS NOT TRUE \
                 LIMIT 1), \
             granted(id) AS ( \
                 SELECT r.\"gid\" FROM {user_groups} r JOIN session ON r.\"uid\" = session.\"user_id\" \
                 UNION SELECT i.\"hid\" FROM {implied_groups} i JOIN granted g ON i.\"gid\" = g.id) \
             SELECT session.\"id\", u.\"id\", u.\"login\", p.\"name\", p.\"lang\", p.\"tz\", \
                    u.\"company_id\", u.\"partner_id\", \
                    ARRAY(SELECT c.\"company_id\" FROM {user_companies} c \
                          WHERE c.\"user_id\" = u.\"id\" ORDER BY c.\"company_id\"), \
                    ARRAY(SELECT id FROM granted ORDER BY id), \
                    ARRAY(SELECT d.\"module\" || '.' || d.\"name\" FROM granted \
                          JOIN {external_identifiers} d ON d.\"model\" = 'res.groups' AND d.\"res_id\" = granted.id \
                          ORDER BY granted.id), \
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
        let lang = row
            .try_get::<Option<String>, _>(4)?
            .filter(|language| !language.is_empty())
            .unwrap_or_else(|| UserContextLoader::DEFAULT_LANGUAGE.to_owned());
        let group_ids: Vec<i64> = row.try_get(9)?;
        let user = UserContext {
            user_id: row.try_get(1)?,
            name: row.try_get::<Option<String>, _>(3)?.unwrap_or_default(),
            login: row.try_get(2)?,
            language: lang.clone(),
            timezone: row
                .try_get::<Option<String>, _>(5)?
                .filter(|timezone| !timezone.is_empty()),
            session_id: Some(row.try_get(0)?),
            company_id,
            company_ids: company_ids.clone(),
            group_ids: group_ids.clone(),
            group_xml_ids: row.try_get(10)?,
        };
        let subject = PermissionSubject {
            user_id: user.user_id,
            partner_id: row.try_get(7)?,
            company_id,
            company_ids,
            group_ids,
            language: lang,
            today: Utc::now().date_naive(),
            generation: row.try_get(11)?,
        };
        Ok(ResolvedSession { user, subject })
    }
}
