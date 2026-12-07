use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{PasswordDigest, SecurityError, SessionToken, UserContext, UserContextLoader};

/// Logs users in and out and resolves session tokens.
pub struct Authenticator;

impl Authenticator {
    pub const SESSION_MODEL: &'static str = "auth.session";
    pub const SESSION_DAYS: i64 = 14;
    /// How long a session waits for its second factor.
    pub const PENDING_MINUTES: i64 = 15;

    pub async fn login(
        environment: &mut Environment,
        login: &str,
        password: &str,
    ) -> Result<(SessionToken, UserContext), SecurityError> {
        let user_id = Self::verify_credentials(environment, login, password).await?;
        Self::open_session(environment, user_id).await
    }

    /// The active user whose login and password these are. An unknown
    /// login or a user without password costs one hash as well, so the
    /// answer's time tells nothing.
    pub async fn verify_credentials(
        environment: &mut Environment,
        login: &str,
        password: &str,
    ) -> Result<i64, SecurityError> {
        let domain = Domain::condition("login", DomainOperator::Equal, json!(login)).and(
            Domain::condition("active", DomainOperator::Equal, json!(true)),
        );
        let users = environment
            .search_read(
                UserContextLoader::USER_MODEL,
                &domain,
                &["password_hash"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        let stored_hash = users
            .first()
            .and_then(|user| user.get("password_hash"))
            .and_then(Value::as_text)
            .unwrap_or_default();
        if stored_hash.is_empty() {
            PasswordDigest::verify_decoy(password).await;
            return Err(SecurityError::InvalidCredentials);
        }
        if !PasswordDigest::verify(password, stored_hash).await {
            return Err(SecurityError::InvalidCredentials);
        }
        let user = users.first().ok_or(SecurityError::InvalidCredentials)?;
        user.get("id")
            .and_then(Value::as_integer)
            .ok_or(SecurityError::InvalidCredentials)
    }

    /// A session of the user, logged in the login log.
    pub async fn open_session(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(SessionToken, UserContext), SecurityError> {
        let token = SessionToken::generate()?;
        let session = FieldValues::new()
            .with("token_hash", token.digest())
            .with("user_id", user_id)
            .with(
                "expires_at",
                Value::DateTime(Utc::now() + Duration::days(Self::SESSION_DAYS)),
            );
        let session = environment
            .create(Self::SESSION_MODEL, vec![session])
            .await?;
        Self::record_login(environment, user_id).await?;
        let mut context = UserContextLoader::load(environment, user_id).await?;
        context.session_id = session.ids().first().copied();
        Ok((token, context))
    }

    /// A session waiting for the user's second factor (Odoo's `pre_uid`):
    /// it opens nothing and expires after `PENDING_MINUTES`.
    pub async fn open_pending_session(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<SessionToken, SecurityError> {
        let token = SessionToken::generate()?;
        let session = FieldValues::new()
            .with("token_hash", token.digest())
            .with("user_id", user_id)
            .with("second_factor_pending", true)
            .with(
                "expires_at",
                Value::DateTime(Utc::now() + Duration::minutes(Self::PENDING_MINUTES)),
            );
        environment
            .create(Self::SESSION_MODEL, vec![session])
            .await?;
        Ok(token)
    }

    /// The session and user of a session still waiting for its second factor.
    pub async fn pending(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<(i64, i64), SecurityError> {
        let domain = Domain::condition("token_hash", DomainOperator::Equal, json!(token.digest()))
            .and(Domain::condition(
                "second_factor_pending",
                DomainOperator::Equal,
                json!(true),
            ))
            .and(Domain::condition(
                "expires_at",
                DomainOperator::Greater,
                json!(Utc::now().to_rfc3339()),
            ));
        let sessions = environment
            .search_read(
                Self::SESSION_MODEL,
                &domain,
                &["user_id"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        let session = sessions.first().ok_or(SecurityError::NotAuthenticated)?;
        let session_id = session
            .get("id")
            .and_then(Value::as_integer)
            .ok_or(SecurityError::NotAuthenticated)?;
        let user_id = session
            .get("user_id")
            .and_then(Value::as_integer)
            .ok_or(SecurityError::NotAuthenticated)?;
        Ok((session_id, user_id))
    }

    /// The second factor was given: the pending session opens for
    /// `SESSION_DAYS` and the login is logged.
    pub async fn complete_pending(
        environment: &mut Environment,
        session_id: i64,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        environment
            .browse(Self::SESSION_MODEL, vec![session_id])
            .write(
                environment,
                FieldValues::new()
                    .with("second_factor_pending", false)
                    .with(
                        "expires_at",
                        Value::DateTime(Utc::now() + Duration::days(Self::SESSION_DAYS)),
                    ),
            )
            .await?;
        Self::record_login(environment, user_id).await?;
        let mut context = UserContextLoader::load(environment, user_id).await?;
        context.session_id = Some(session_id);
        Ok(context)
    }

    /// The login log (`res.users.log`, created by the user who logged in)
    /// and the user's `login_date`, in one statement.
    async fn record_login(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(), SecurityError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let sql = format!(
            "WITH logged AS (INSERT INTO res_users_log (create_uid, create_date, write_uid, write_date) \
                 VALUES ({user}, now(), {user}, now()) RETURNING create_date) \
             UPDATE res_users SET login_date = (SELECT create_date FROM logged) WHERE id = {user}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    pub async fn resolve(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<UserContext, SecurityError> {
        let domain = Domain::condition("token_hash", DomainOperator::Equal, json!(token.digest()))
            .and(Domain::condition(
                "expires_at",
                DomainOperator::Greater,
                json!(Utc::now().to_rfc3339()),
            ))
            .and(Domain::condition(
                "second_factor_pending",
                DomainOperator::NotEqual,
                json!(true),
            ));
        let sessions = environment
            .search_read(
                Self::SESSION_MODEL,
                &domain,
                &["user_id"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        let session = sessions.first().ok_or(SecurityError::NotAuthenticated)?;
        let user_id = session
            .get("user_id")
            .and_then(Value::as_integer)
            .ok_or(SecurityError::NotAuthenticated)?;
        let mut context = UserContextLoader::load(environment, user_id).await?;
        context.session_id = session.get("id").and_then(Value::as_integer);
        Ok(context)
    }

    /// Fails unless `password` is the password of the user, for actions that
    /// ask for it again (Odoo's identity check).
    pub async fn verify_password(
        environment: &mut Environment,
        user_id: i64,
        password: &str,
    ) -> Result<(), SecurityError> {
        environment.enter_sudo();
        let users = environment
            .browse(UserContextLoader::USER_MODEL, vec![user_id])
            .read(environment, &["password_hash"])
            .await;
        environment.leave_sudo();
        let users = users?;
        let stored_hash = users
            .first()
            .and_then(|user| user.get("password_hash"))
            .and_then(Value::as_text)
            .unwrap_or_default();
        if stored_hash.is_empty() || !PasswordDigest::verify(password, stored_hash).await {
            return Err(SecurityError::InvalidCredentials);
        }
        Ok(())
    }

    pub async fn logout(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<(), SecurityError> {
        let domain = Domain::condition("token_hash", DomainOperator::Equal, json!(token.digest()));
        let sessions = environment
            .search(Self::SESSION_MODEL, &domain, &SearchOptions::new())
            .await?;
        sessions.unlink(environment).await?;
        Ok(())
    }

    /// Sets the password of the user of `login` and closes their other sessions.
    pub async fn set_password(
        environment: &mut Environment,
        login: &str,
        password: &str,
    ) -> Result<(), SecurityError> {
        let domain = Domain::condition("login", DomainOperator::Equal, json!(login));
        let users = environment
            .search(
                UserContextLoader::USER_MODEL,
                &domain,
                &SearchOptions::new(),
            )
            .await?;
        if users.is_empty() {
            return Err(SecurityError::InvalidCredentials);
        }
        users
            .write(
                environment,
                FieldValues::new().with("password_hash", PasswordDigest::hash(password).await?),
            )
            .await?;
        Self::close_other_sessions(environment, users.ids()).await
    }

    /// After a password change or reset: every session of the users but
    /// the environment's own ends, so a stolen session does not outlive it.
    async fn close_other_sessions(
        environment: &mut Environment,
        user_ids: &[i64],
    ) -> Result<(), SecurityError> {
        let mut domain = Domain::condition("user_id", DomainOperator::In, json!(user_ids));
        if let Some(current) = environment.session_id() {
            domain = domain.and(Domain::condition(
                "id",
                DomainOperator::NotEqual,
                json!(current),
            ));
        }
        environment.enter_sudo();
        let closed = match environment
            .search(Self::SESSION_MODEL, &domain, &SearchOptions::new())
            .await
        {
            Ok(sessions) => sessions.unlink(environment).await,
            Err(error) => Err(error),
        };
        environment.leave_sudo();
        Ok(closed?)
    }
}
