use crisol_core::{BoxFuture, Domain, ExternalIdentifier, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ExternalIdentifierRecord, ModelSchema, OrmError, SearchOptions};
use crisol_security::{
    ApiKeyHolder, Identity, IdentityProvider, Membership, PermissionState, SecurityError,
    SessionIdentity, SessionQuery, StoredCredentials, UserContext,
};
use serde_json::json;
use sqlx::Row;

use super::{GroupClosure, RelationTable};
use crate::models::{ApiKey, Group, Partner, User, UserLog};

pub struct UserIdentity;

impl UserIdentity {
    const PASSWORD_HASH: &'static str = "password_hash";

    async fn credentials(
        environment: &mut Environment,
        login: &str,
    ) -> Result<Option<StoredCredentials>, SecurityError> {
        let domain = Domain::equal("login", json!(login))
            .and(Domain::equal(ModelSchema::ACTIVE, json!(true)));
        let users = environment
            .search_read(
                User::NAME,
                &domain,
                &[Self::PASSWORD_HASH],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(users.first().and_then(|user| {
            Some(StoredCredentials {
                user_id: user.get(ModelSchema::ID).and_then(Value::as_integer)?,
                password_hash: Self::stored_hash(user).to_owned(),
            })
        }))
    }

    async fn password_hash(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<Option<String>, SecurityError> {
        let users = environment
            .browse(User::NAME, vec![user_id])
            .read(environment, &[Self::PASSWORD_HASH])
            .await?;
        Ok(users.first().map(|user| Self::stored_hash(user).to_owned()))
    }

    async fn store_password(
        environment: &mut Environment,
        login: &str,
        password_hash: &str,
    ) -> Result<Vec<i64>, SecurityError> {
        let users = environment
            .search(
                User::NAME,
                &Domain::equal("login", json!(login)),
                &SearchOptions::new(),
            )
            .await?;
        if !users.is_empty() {
            users
                .write(
                    environment,
                    FieldValues::new().with(Self::PASSWORD_HASH, password_hash),
                )
                .await?;
        }
        Ok(users.ids().to_vec())
    }

    fn stored_hash(user: &FieldValues) -> &str {
        user.get(Self::PASSWORD_HASH)
            .and_then(Value::as_text)
            .unwrap_or_default()
    }

    async fn record_login(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(), SecurityError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let users_log = SqlIdentifier::quote(UserLog::TABLE)?;
        let users = SqlIdentifier::quote(User::TABLE)?;
        let sql = format!(
            "WITH logged AS (INSERT INTO {users_log} (create_uid, create_date, write_uid, write_date) \
                 VALUES ({user}, now(), {user}, now()) RETURNING create_date) \
             UPDATE {users} SET login_date = (SELECT create_date FROM logged) WHERE id = {user}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    async fn context(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        let fields = [
            "name",
            "login",
            "lang",
            "tz",
            ModelSchema::ACTIVE,
            "company_id",
            "company_ids",
        ];
        let users = environment
            .browse(User::NAME, vec![user_id])
            .read(environment, &fields)
            .await?;
        let user = users.first().ok_or(SecurityError::NotAuthenticated)?;
        if user.get(ModelSchema::ACTIVE) != Some(&Value::Boolean(true)) {
            return Err(SecurityError::NotAuthenticated);
        }
        let text = |field: &str| {
            user.get(field)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let (company_id, company_ids) = UserContext::settled_companies(
            user.get("company_id")
                .and_then(Value::as_integer)
                .unwrap_or_default(),
            match user.get("company_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            },
        );
        let (group_ids, group_xml_ids) = Self::groups(environment, user_id).await?;
        Ok(UserContext {
            user_id,
            name: text("name"),
            login: text("login"),
            language: Some(text("lang"))
                .filter(|language| !language.is_empty())
                .unwrap_or_else(|| UserContext::DEFAULT_LANGUAGE.to_owned()),
            timezone: Some(text("tz")).filter(|timezone| !timezone.is_empty()),
            session_id: None,
            company_id,
            company_ids,
            group_ids,
            group_xml_ids,
        })
    }

    async fn groups(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(Vec<i64>, Vec<ExternalIdentifier>), OrmError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let group_model = parameters.push_text(Group::NAME);
        let granted = GroupClosure::granted_to(environment.registry(), &user)?;
        let external_identifiers = SqlIdentifier::quote(ExternalIdentifierRecord::TABLE)?;
        let sql = format!(
            "WITH RECURSIVE {granted} \
             SELECT granted.id, data.module, data.name FROM granted \
             LEFT JOIN {external_identifiers} data ON data.model = {group_model} AND data.res_id = granted.id \
             ORDER BY granted.id"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut ids = Vec::with_capacity(rows.len());
        let mut xml_ids = Vec::new();
        for row in &rows {
            ids.push(row.try_get::<i64, _>(0)?);
            if let Some(module) = row.try_get::<Option<String>, _>(1)? {
                xml_ids.push(ExternalIdentifier::new(
                    module,
                    row.try_get::<String, _>(2)?,
                ));
            }
        }
        Ok((ids, xml_ids))
    }

    async fn session_identity(
        environment: &mut Environment,
        session: &SessionQuery,
    ) -> Result<Option<SessionIdentity>, SecurityError> {
        let mut parameters = SqlParameters::new();
        let live_session = session.live_session(&mut parameters)?;
        let group_model = parameters.push_text(Group::NAME);
        let registry = environment.registry().clone();
        let alias = SqlIdentifier::quote(SessionQuery::ALIAS)?;
        let granted =
            GroupClosure::granted_to(&registry, &format!("SELECT \"user_id\" FROM {alias}"))?;
        let generation = PermissionState::current_generation()?;
        let companies = RelationTable::of(&registry, User::NAME, "company_ids")?;
        let (user_companies, company_user, company) = (
            &companies.table,
            &companies.column,
            &companies.comodel_column,
        );
        let users = SqlIdentifier::quote(User::TABLE)?;
        let partners = SqlIdentifier::quote(Partner::TABLE)?;
        let external_identifiers = SqlIdentifier::quote(ExternalIdentifierRecord::TABLE)?;
        let sql = format!(
            "WITH RECURSIVE {live_session}, \
             {granted}, \
             identified AS ( \
                 SELECT d.\"id\", d.\"res_id\" AS \"group_id\", d.\"module\", d.\"name\" \
                 FROM {external_identifiers} d JOIN granted ON d.\"res_id\" = granted.\"id\" \
                 WHERE d.\"model\" = {group_model}) \
             SELECT {alias}.\"id\", u.\"id\", u.\"login\", p.\"name\", p.\"lang\", p.\"tz\", \
                    u.\"company_id\", u.\"partner_id\", \
                    ARRAY(SELECT c.{company} FROM {user_companies} c \
                          WHERE c.{company_user} = u.\"id\" ORDER BY c.{company}), \
                    ARRAY(SELECT id FROM granted ORDER BY id), \
                    ARRAY(SELECT \"module\" FROM identified ORDER BY \"group_id\", \"id\"), \
                    ARRAY(SELECT \"name\" FROM identified ORDER BY \"group_id\", \"id\"), \
                    {generation} \
             FROM {alias} JOIN {users} u ON u.\"id\" = {alias}.\"user_id\" AND u.\"active\" \
             JOIN {partners} p ON p.\"id\" = u.\"partner_id\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let (company_id, company_ids) =
            UserContext::settled_companies(row.try_get(6)?, row.try_get(8)?);
        let user = UserContext {
            user_id: row.try_get(1)?,
            name: row.try_get::<Option<String>, _>(3)?.unwrap_or_default(),
            login: row.try_get(2)?,
            language: row
                .try_get::<Option<String>, _>(4)?
                .filter(|language| !language.is_empty())
                .unwrap_or_else(|| UserContext::DEFAULT_LANGUAGE.to_owned()),
            timezone: row
                .try_get::<Option<String>, _>(5)?
                .filter(|timezone| !timezone.is_empty()),
            session_id: None,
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
        Ok(Some(SessionIdentity {
            session_id: row.try_get(0)?,
            generation: row.try_get(12)?,
            identity: Identity {
                user,
                partner_id: row.try_get(7)?,
            },
        }))
    }

    async fn membership(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<Membership, SecurityError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let granted = GroupClosure::granted_to(environment.registry(), &user)?;
        let generation = PermissionState::current_generation()?;
        let users = SqlIdentifier::quote(User::TABLE)?;
        // Groups and generation come from one statement: the cache would keep older groups under a newer generation.
        let sql = format!(
            "WITH RECURSIVE {granted} \
             SELECT ARRAY(SELECT \"id\" FROM granted ORDER BY \"id\"), \
                    {generation}, \
                    (SELECT \"partner_id\" FROM {users} WHERE \"id\" = {user})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or(SecurityError::NotAuthenticated)?;
        Ok(Membership {
            group_ids: row.try_get(0)?,
            generation: row.try_get(1)?,
            partner_id: row.try_get(2)?,
        })
    }

    async fn api_key(
        environment: &mut Environment,
        index: &str,
        digest: &str,
    ) -> Result<Option<ApiKeyHolder>, SecurityError> {
        let domain = Domain::equal("index", json!(index)).and(Domain::equal("key", json!(digest)));
        let keys = environment
            .search_read(
                ApiKey::NAME,
                &domain,
                &["user_id", "scope", "expiration_date"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(keys.first().and_then(|found| {
            Some(ApiKeyHolder {
                user_id: found.get("user_id").and_then(Value::as_integer)?,
                scope: found
                    .get("scope")
                    .and_then(Value::as_text)
                    .map(str::to_owned),
                expires_at: match found.get("expiration_date") {
                    Some(Value::DateTime(moment)) => Some(*moment),
                    _ => None,
                },
            })
        }))
    }
}

impl IdentityProvider for UserIdentity {
    fn credentials<'a>(
        &'a self,
        environment: &'a mut Environment,
        login: &'a str,
    ) -> BoxFuture<'a, Result<Option<StoredCredentials>, SecurityError>> {
        Box::pin(Self::credentials(environment, login))
    }

    fn password_hash<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Option<String>, SecurityError>> {
        Box::pin(Self::password_hash(environment, user_id))
    }

    fn store_password<'a>(
        &'a self,
        environment: &'a mut Environment,
        login: &'a str,
        password_hash: &'a str,
    ) -> BoxFuture<'a, Result<Vec<i64>, SecurityError>> {
        Box::pin(Self::store_password(environment, login, password_hash))
    }

    fn record_login<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<(), SecurityError>> {
        Box::pin(Self::record_login(environment, user_id))
    }

    fn context<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<UserContext, SecurityError>> {
        Box::pin(Self::context(environment, user_id))
    }

    fn session_identity<'a>(
        &'a self,
        environment: &'a mut Environment,
        session: &'a SessionQuery,
    ) -> BoxFuture<'a, Result<Option<SessionIdentity>, SecurityError>> {
        Box::pin(Self::session_identity(environment, session))
    }

    fn membership<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Membership, SecurityError>> {
        Box::pin(Self::membership(environment, user_id))
    }

    fn api_key<'a>(
        &'a self,
        environment: &'a mut Environment,
        index: &'a str,
        digest: &'a str,
    ) -> BoxFuture<'a, Result<Option<ApiKeyHolder>, SecurityError>> {
        Box::pin(Self::api_key(environment, index, digest))
    }
}
