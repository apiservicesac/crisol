//! Sessions, passwords and their limits.

use crate::support::PermissionFixture;
use crisol_core::FieldValues;
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_security::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, SecurityError, SessionLoader,
    SessionToken,
};

/// An internal user whose password is `<login>-password`.
async fn internal_user(fixture: &PermissionFixture, login: &str) -> i64 {
    let mut admin = fixture.superuser().await;
    let internal = fixture.reference(&mut admin, "base.group_user").await;
    let user = fixture.user(&mut admin, login, vec![internal]).await;
    Authenticator::set_password(&mut admin, login, &format!("{login}-password"))
        .await
        .unwrap();
    admin.commit().await.unwrap();
    user
}

async fn log_in(fixture: &PermissionFixture, login: &str, password: &str) -> SessionToken {
    let mut environment = fixture.superuser().await;
    let user_id = Authenticator::verify_credentials(&mut environment, login, password)
        .await
        .unwrap();
    let (token, _) = Authenticator::open_session(&mut environment, user_id)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    token
}

async fn is_open(fixture: &PermissionFixture, token: &SessionToken) -> bool {
    let mut environment = fixture.superuser().await;
    match SessionLoader::load(&mut environment, token).await {
        Ok(_) => true,
        Err(SecurityError::NotAuthenticated) => false,
        Err(other) => panic!("unexpected error {other}"),
    }
}

async fn session_id(environment: &mut Environment, token: &SessionToken) -> i64 {
    SessionLoader::load(environment, token)
        .await
        .unwrap()
        .user
        .session_id
        .unwrap()
}

#[tokio::test]
async fn changing_the_password_closes_the_other_sessions() {
    let fixture = PermissionFixture::create("authentication_password_sessions").await;
    internal_user(&fixture, "bob").await;
    let current = log_in(&fixture, "bob", "bob-password").await;
    let stolen = log_in(&fixture, "bob", "bob-password").await;

    let mut environment = fixture.superuser().await;
    let current_id = session_id(&mut environment, &current).await;
    let mut environment = environment.with_context(|context| context.with_session(current_id));
    Authenticator::set_password(&mut environment, "bob", "bob-new-password")
        .await
        .unwrap();
    environment.commit().await.unwrap();
    assert!(
        is_open(&fixture, &current).await,
        "the session that changed it stays"
    );
    assert!(
        !is_open(&fixture, &stolen).await,
        "every other session is closed"
    );

    let mut environment = fixture.superuser().await;
    Authenticator::set_password(&mut environment, "bob", "bob-reset-password")
        .await
        .unwrap();
    environment.commit().await.unwrap();
    assert!(
        !is_open(&fixture, &current).await,
        "a reset without a session closes them all"
    );
}

#[test]
fn the_attempt_limiter_counts_per_kind_and_key() {
    let limiter = AttemptLimiter::new();
    let kind = AttemptKind::FAILED_LOGIN_BY_LOGIN;
    for _ in 0..kind.limit {
        limiter.check(kind, "Ana").unwrap();
        limiter.record(kind, "Ana");
    }
    assert!(matches!(
        limiter.check(kind, " ana "),
        Err(SecurityError::TooManyAttempts { retry_after }) if retry_after <= kind.window
    ));
    limiter.check(kind, "bob").unwrap();
    limiter
        .check(AttemptKind::FAILED_LOGIN_BY_ADDRESS, "ana")
        .unwrap();
    limiter.clear(kind, "ana");
    limiter.check(kind, "ana").unwrap();
    let reset = AttemptKind::new("module.reset_by_login", 3, AttemptKind::FIFTEEN_MINUTES);
    for _ in 0..reset.limit {
        limiter.attempt(reset, "ana").unwrap();
    }
    assert!(limiter.attempt(reset, "ana").is_err());
}

/// Moves every session into the past, as if their time had run out.
async fn expire_sessions(fixture: &PermissionFixture) {
    let mut environment = fixture.superuser().await;
    environment
        .execute(SqlStatement::new(
            "UPDATE auth_session SET expires_at = now() - interval '1 minute'".to_owned(),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
    environment.commit().await.unwrap();
}

#[tokio::test]
async fn expired_sessions_open_nothing() {
    let fixture = PermissionFixture::create("authentication_expired").await;
    let bob = internal_user(&fixture, "bob").await;
    let session = log_in(&fixture, "bob", "bob-password").await;
    let mut environment = fixture.superuser().await;
    let pending = Authenticator::open_pending_session(&mut environment, bob)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let mut environment = fixture.superuser().await;
    assert!(
        Authenticator::pending(&mut environment, &pending)
            .await
            .is_ok()
    );
    drop(environment);
    assert!(is_open(&fixture, &session).await);

    expire_sessions(&fixture).await;
    assert!(
        !is_open(&fixture, &session).await,
        "a session ends when it expires"
    );
    let mut environment = fixture.superuser().await;
    assert!(
        matches!(
            Authenticator::pending(&mut environment, &pending).await,
            Err(SecurityError::NotAuthenticated)
        ),
        "a second factor cannot be given after the pending session expired"
    );
}

#[tokio::test]
async fn archived_users_lose_their_sessions_and_keys() {
    let fixture = PermissionFixture::create("authentication_archived").await;
    let bob = internal_user(&fixture, "bob").await;
    let session = log_in(&fixture, "bob", "bob-password").await;
    let mut environment = fixture.superuser().await;
    let key = ApiKeyAuthenticator::generate(&mut environment, bob, "Script", None, None)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let mut environment = fixture.superuser().await;
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &key)
            .await
            .is_ok()
    );
    environment
        .browse("res.users", vec![bob])
        .write(&mut environment, FieldValues::new().with("active", false))
        .await
        .unwrap();
    environment.commit().await.unwrap();
    assert!(
        !is_open(&fixture, &session).await,
        "an archived user's session opens nothing"
    );
    let mut environment = fixture.superuser().await;
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &key)
            .await
            .is_err(),
        "nor does their API key"
    );
    assert!(matches!(
        Authenticator::verify_credentials(&mut environment, "bob", "bob-password").await,
        Err(SecurityError::InvalidCredentials)
    ));
}
