use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{
    Identities, PasswordDigest, SecurityError, Session, SessionToken, UserContext,
    UserContextLoader,
};

pub struct Authenticator;

impl Authenticator {
    pub const SESSION_DAYS: i64 = 14;
    pub(crate) const PENDING_MINUTES: i64 = 15;

    pub async fn verify_credentials(
        environment: &mut Environment,
        login: &str,
        password: &str,
    ) -> Result<i64, SecurityError> {
        let provider = Identities::provider(environment)?;
        let credentials = provider
            .credentials(environment, login)
            .await?
            .filter(|credentials| !credentials.password_hash.is_empty());
        let Some(credentials) = credentials else {
            // Unknown logins cost one hash too, so timing does not reveal which exist.
            PasswordDigest::verify_decoy(password).await;
            return Err(SecurityError::InvalidCredentials);
        };
        if !PasswordDigest::verify(password, &credentials.password_hash).await {
            return Err(SecurityError::InvalidCredentials);
        }
        Ok(credentials.user_id)
    }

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
        let session = environment.create(Session::NAME, vec![session]).await?;
        Self::record_login(environment, user_id).await?;
        let mut context = UserContextLoader::load(environment, user_id).await?;
        context.session_id = session.ids().first().copied();
        Ok((token, context))
    }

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
        environment.create(Session::NAME, vec![session]).await?;
        Ok(token)
    }

    pub async fn pending(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<(i64, i64), SecurityError> {
        let domain = Domain::equal("token_hash", json!(token.digest()))
            .and(Domain::equal("second_factor_pending", json!(true)))
            .and(Domain::later_than("expires_at", Utc::now()));
        let sessions = environment
            .search_read(
                Session::NAME,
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

    pub async fn complete_pending(
        environment: &mut Environment,
        session_id: i64,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        environment
            .browse(Session::NAME, vec![session_id])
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

    async fn record_login(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(), SecurityError> {
        Identities::provider(environment)?
            .record_login(environment, user_id)
            .await
    }

    pub async fn verify_password(
        environment: &mut Environment,
        user_id: i64,
        password: &str,
    ) -> Result<(), SecurityError> {
        let provider = Identities::provider(environment)?;
        let stored_hash = environment
            .as_superuser(async |environment| provider.password_hash(environment, user_id).await)
            .await?
            .unwrap_or_default();
        if stored_hash.is_empty() || !PasswordDigest::verify(password, &stored_hash).await {
            return Err(SecurityError::InvalidCredentials);
        }
        Ok(())
    }

    pub async fn logout(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<(), SecurityError> {
        let domain = Domain::equal("token_hash", json!(token.digest()));
        let sessions = environment
            .search(Session::NAME, &domain, &SearchOptions::new())
            .await?;
        sessions.unlink(environment).await?;
        Ok(())
    }

    pub async fn set_password(
        environment: &mut Environment,
        login: &str,
        password: &str,
    ) -> Result<(), SecurityError> {
        let provider = Identities::provider(environment)?;
        let password_hash = PasswordDigest::hash(password).await?;
        let user_ids = provider
            .store_password(environment, login, &password_hash)
            .await?;
        if user_ids.is_empty() {
            return Err(SecurityError::InvalidCredentials);
        }
        Self::close_other_sessions(environment, &user_ids).await
    }

    async fn close_other_sessions(
        environment: &mut Environment,
        user_ids: &[i64],
    ) -> Result<(), SecurityError> {
        let mut domain = Domain::is_in("user_id", json!(user_ids));
        if let Some(current) = environment.context().session_id() {
            domain = domain.and(Domain::condition(
                "id",
                DomainOperator::NotEqual,
                json!(current),
            ));
        }
        environment
            .as_superuser(async |environment| {
                environment
                    .search(Session::NAME, &domain, &SearchOptions::new())
                    .await?
                    .unlink(environment)
                    .await
            })
            .await?;
        Ok(())
    }
}
