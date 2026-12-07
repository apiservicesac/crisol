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

#[tokio::test]
async fn relational_paths_follow_the_read_rules_of_the_comodel() {
    let fixture = PermissionFixture::create("negative_relational_rules").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut admin = fixture.superuser().await;
    let internal = fixture.reference(&mut admin, "base.group_user").await;
    let carla = fixture.user(&mut admin, "carla", vec![internal]).await;
    admin
        .browse("res.users", vec![carla])
        .write(
            &mut admin,
            FieldValues::new()
                .with("city", "Cusco")
                .with("comment", "secret plan"),
        )
        .await
        .unwrap();
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "restrict")
                .with("operations", "read")
                .with("domain", "[[\"city\", \"!=\", \"Cusco\"]]"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(bob).await;
    assert_eq!(
        search_users(&mut environment, json!([["login", "=", "carla"]])).await,
        vec![carla],
        "the user itself stays readable"
    );
    for domain in [
        json!([["partner_id.city", "=", "Cusco"]]),
        json!([["partner_id.comment", "ilike", "secret"]]),
        json!([["partner_id", "any", [["city", "=", "Cusco"]]]]),
        json!([["city", "=", "Cusco"]]),
        json!([["comment", "ilike", "secret"]]),
    ] {
        assert_eq!(
            search_users(&mut environment, domain.clone()).await,
            Vec::<i64>::new(),
            "{domain} must not see through the partner the user cannot read"
        );
    }
    let negated = search_users(
        &mut environment,
        json!([
            ["login", "=", "carla"],
            ["partner_id", "not any", [["city", "=", "Cusco"]]]
        ]),
    )
    .await;
    assert_eq!(
        negated,
        vec![carla],
        "an unreadable partner matches nothing"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    assert_eq!(
        search_users(&mut admin, json!([["partner_id.city", "=", "Cusco"]])).await,
        vec![carla],
        "the superuser still searches through every record"
    );
}

#[tokio::test]
async fn delegated_fields_follow_the_field_access_of_their_parent() {
    let fixture = PermissionFixture::create("negative_delegated_fields").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut admin = fixture.superuser().await;
    let admin_user = search_users(&mut admin, json!([["login", "=", "admin"]])).await[0];
    admin
        .browse("res.users", vec![admin_user])
        .write(
            &mut admin,
            FieldValues::new().with("phone", "+51 999 111 222"),
        )
        .await
        .unwrap();
    admin
        .create(
            "crisol.field.access",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("field", "phone")
                    .with("level", "hidden"),
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("field", "email")
                    .with("level", "readonly"),
            ],
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(bob).await;
    let rows = environment
        .browse("res.users", vec![admin_user, bob])
        .read(&mut environment, &["name", "phone"])
        .await
        .unwrap();
    assert!(
        rows.iter()
            .all(|row| row.get("name").is_some() && row.get("phone").is_none()),
        "the delegated field is hidden like the partner's: {rows:?}"
    );
    for domain in [
        json!([["phone", "=like", "+51%"]]),
        json!([["partner_id.phone", "=like", "+51%"]]),
    ] {
        assert_field_denied(
            environment
                .search(
                    "res.users",
                    &DomainParser::parse(&domain).unwrap(),
                    &SearchOptions::new(),
                )
                .await,
            "phone",
        );
    }
    assert_field_denied(
        environment
            .search(
                "res.users",
                &Domain::all(),
                &SearchOptions::new().order("phone"),
            )
            .await,
        "phone",
    );
    assert_field_denied(
        environment
            .browse("res.users", vec![bob])
            .write(
                &mut environment,
                FieldValues::new().with("email", "bob@example.com"),
            )
            .await,
        "email",
    );
    environment
        .browse("res.users", vec![bob])
        .write(
            &mut environment,
            FieldValues::new().with("name", "Bob Renamed"),
        )
        .await
        .unwrap();
}
