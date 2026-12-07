//! A restricted user tries every path around the permission engine: each
//! one must fail or show nothing.

use crate::support::PermissionFixture;
use crisol_core::{Domain, DomainOperator, DomainParser, FieldValues};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::Authenticator;
use serde_json::json;

/// An internal user (`base.group_user` only) whose password is `<login>-password`.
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

fn assert_field_denied<T: std::fmt::Debug>(result: Result<T, OrmError>, field_name: &str) {
    match result {
        Err(OrmError::FieldAccessDenied { field, .. }) => assert_eq!(field, field_name),
        other => panic!("expected the field `{field_name}` to be denied, got {other:?}"),
    }
}

async fn search_users(environment: &mut Environment, domain: serde_json::Value) -> Vec<i64> {
    environment
        .search(
            "res.users",
            &DomainParser::parse(&domain).unwrap(),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()
        .to_vec()
}

#[tokio::test]
async fn sensitive_fields_cannot_be_grouped_filtered_or_ordered() {
    let fixture = PermissionFixture::create("negative_sensitive").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut environment = fixture.as_user(bob).await;

    assert_field_denied(
        environment
            .read_group("res.users", &Domain::all(), "password_hash", &[])
            .await,
        "password_hash",
    );
    let by_hash = DomainParser::parse(&json!([
        ["login", "=", "admin"],
        ["password_hash", "=like", "$argon2id$%"]
    ]))
    .unwrap();
    assert_field_denied(
        environment
            .search("res.users", &by_hash, &SearchOptions::new())
            .await,
        "password_hash",
    );
    assert_field_denied(
        environment.search_count("res.users", &by_hash).await,
        "password_hash",
    );
    assert_field_denied(
        environment
            .search(
                "res.users",
                &Domain::all(),
                &SearchOptions::new().order("password_hash desc"),
            )
            .await,
        "password_hash",
    );
    let through_relation =
        DomainParser::parse(&json!([["user_ids.password_hash", "=like", "$argon2id$%"]])).unwrap();
    assert_field_denied(
        environment
            .search("res.partner", &through_relation, &SearchOptions::new())
            .await,
        "password_hash",
    );
    let through_any = DomainParser::parse(&json!([[
        "user_ids",
        "any",
        [["password_hash", "!=", false]]
    ]]))
    .unwrap();
    assert_field_denied(
        environment
            .search("res.partner", &through_any, &SearchOptions::new())
            .await,
        "password_hash",
    );
    let rows = environment
        .browse("res.users", vec![bob])
        .read(&mut environment, &["login", "password_hash"])
        .await
        .unwrap();
    assert!(rows[0].get("login").is_some() && rows[0].get("password_hash").is_none());
    assert_field_denied(
        environment
            .browse("res.users", vec![bob])
            .write(
                &mut environment,
                FieldValues::new().with("password_hash", "$argon2id$forged"),
            )
            .await,
        "password_hash",
    );
}

#[tokio::test]
async fn the_engine_itself_still_reads_sensitive_fields() {
    let fixture = PermissionFixture::create("negative_sensitive_internal").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut environment = fixture.as_user(bob).await;
    Authenticator::verify_password(&mut environment, bob, "bob-password")
        .await
        .unwrap();
    let by_login = Domain::condition("login", DomainOperator::Equal, json!("bob"));
    assert_eq!(
        search_users(&mut environment, json!([["login", "=", "bob"]])).await,
        vec![bob]
    );
    assert_eq!(
        environment
            .search_count("res.users", &by_login)
            .await
            .unwrap(),
        1
    );
}
