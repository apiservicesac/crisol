//! Sessions, passwords and their limits.

use crate::support::PermissionFixture;
use crisol_orm::Environment;
use crisol_security::{AttemptKind, AttemptLimiter, Authenticator, SecurityError, SessionToken};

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
    let (token, _) = Authenticator::login(&mut environment, login, password)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    token
}

async fn is_open(fixture: &PermissionFixture, token: &SessionToken) -> bool {
    let mut environment = fixture.superuser().await;
    match Authenticator::resolve(&mut environment, token).await {
        Ok(_) => true,
        Err(SecurityError::NotAuthenticated) => false,
        Err(other) => panic!("unexpected error {other}"),
    }
}

async fn session_id(environment: &mut Environment, token: &SessionToken) -> i64 {
    Authenticator::resolve(environment, token)
        .await
        .unwrap()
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
    let mut environment = environment.with_session(current_id);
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
    let kind = AttemptKind::FailedLoginByLogin;
    for _ in 0..kind.limit() {
        limiter.check(kind, "Ana").unwrap();
        limiter.record(kind, "Ana");
    }
    assert!(matches!(
        limiter.check(kind, " ana "),
        Err(SecurityError::TooManyAttempts { retry_after }) if retry_after <= kind.window()
    ));
    limiter.check(kind, "bob").unwrap();
    limiter
        .check(AttemptKind::FailedLoginByAddress, "ana")
        .unwrap();
    limiter.clear(kind, "ana");
    limiter.check(kind, "ana").unwrap();
    let reset = AttemptKind::PasswordResetByLogin;
    for _ in 0..reset.limit() {
        limiter.attempt(reset, "ana").unwrap();
    }
    assert!(limiter.attempt(reset, "ana").is_err());
}
