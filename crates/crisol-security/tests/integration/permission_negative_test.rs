//! A restricted user tries every path around the permission engine: each
//! one must fail or show nothing.

use crate::support::PermissionFixture;
use crisol_core::{CrisolError, Domain, DomainOperator, DomainParser, FieldValues, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::{Authenticator, UserContextLoader};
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

#[tokio::test]
async fn users_cannot_move_to_another_company_or_contact() {
    let fixture = PermissionFixture::create("negative_own_company").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut admin = fixture.superuser().await;
    let other_company = admin
        .create(
            "res.company",
            vec![FieldValues::new().with("name", "Second Co")],
        )
        .await
        .unwrap()
        .ids()[0];
    let other_partner = fixture.partners(&mut admin, &["Lima"]).await[0];
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(bob).await;
    for (field_name, value) in [("company_id", other_company), ("partner_id", other_partner)] {
        assert_field_denied(
            environment
                .browse("res.users", vec![bob])
                .write(&mut environment, FieldValues::new().with(field_name, value))
                .await,
            field_name,
        );
    }
    drop(environment);

    let mut admin = fixture.superuser().await;
    let outside = admin
        .browse("res.users", vec![bob])
        .write(
            &mut admin,
            FieldValues::new().with("company_id", other_company),
        )
        .await;
    assert!(
        matches!(outside, Err(OrmError::Core(CrisolError::Validation(_)))),
        "the company must be one of the user's companies: {outside:?}"
    );
    drop(admin);

    let mut admin = fixture.superuser().await;
    let bob_partner = admin
        .browse("res.users", vec![bob])
        .read(&mut admin, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    let shared = admin
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("login", "impostor")
                    .with("partner_id", bob_partner)
                    .with("company_id", 1)
                    .with("company_ids", Value::Ids(vec![1])),
            ],
        )
        .await;
    assert!(shared.is_err(), "two users cannot share a contact");
    drop(admin);

    let mut admin = fixture.database.environment().await;
    let mut parameters = SqlParameters::new();
    let company = parameters.push_ids(&[other_company]);
    let user = parameters.push_ids(&[bob]);
    admin
        .execute(SqlStatement::new(
            format!("UPDATE res_users SET company_id = ({company})[1] WHERE id = ({user})[1]"),
            parameters,
        ))
        .await
        .unwrap();
    let context = UserContextLoader::load(&mut admin, bob).await.unwrap();
    assert_eq!(
        context.company_ids,
        vec![1],
        "a company outside company_ids is not allowed"
    );
    assert_eq!(
        context.company_id, 1,
        "the first allowed company replaces it"
    );
}

#[tokio::test]
async fn children_written_with_their_parent_need_their_own_create_access() {
    let fixture = PermissionFixture::create("negative_nested_writes").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut environment = fixture.as_user(bob).await;
    let forged_device = environment
        .browse("res.users", vec![bob])
        .write(
            &mut environment,
            FieldValues::new().with(
                "device_ids",
                Value::Children(vec![
                    FieldValues::new().with("session_identifier", "forged-session"),
                ]),
            ),
        )
        .await;
    assert!(
        matches!(forged_device, Err(OrmError::OperationDenied { ref model, .. }) if model == "res.device"),
        "users only read their devices: {forged_device:?}"
    );
    environment
        .browse("res.users", vec![bob])
        .write(
            &mut environment,
            FieldValues::new().with("signature", "<p>Bob</p>"),
        )
        .await
        .expect("writing their own preferences stays allowed");
}

/// A second company with one contact, and bob, an internal user who
/// manages contacts in the first company only.
async fn two_companies(fixture: &PermissionFixture) -> (i64, i64, i64) {
    let mut admin = fixture.superuser().await;
    let internal = fixture.reference(&mut admin, "base.group_user").await;
    let contacts = fixture
        .reference(&mut admin, "base.group_partner_manager")
        .await;
    let bob = fixture
        .user(&mut admin, "bob", vec![internal, contacts])
        .await;
    let second = admin
        .create(
            "res.company",
            vec![FieldValues::new().with("name", "Second Co")],
        )
        .await
        .unwrap()
        .ids()[0];
    let foreign = admin
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Foreign client")
                    .with("city", "Quito")
                    .with("company_id", second),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    admin.commit().await.unwrap();
    (bob, second, foreign)
}

#[tokio::test]
async fn records_of_another_company_stay_out_of_every_path() {
    let fixture = PermissionFixture::create("negative_companies").await;
    let (bob, second, foreign) = two_companies(&fixture).await;
    let mut environment = fixture.as_user(bob).await;
    let by_city = DomainParser::parse(&json!([["city", "=", "Quito"]])).unwrap();
    assert!(
        environment
            .search("res.partner", &by_city, &SearchOptions::new())
            .await
            .unwrap()
            .is_empty()
    );
    let groups = environment
        .read_group("res.partner", &by_city, "city", &[])
        .await
        .unwrap();
    assert!(groups.is_empty(), "groupings count visible records only");
    assert!(matches!(
        environment
            .browse("res.partner", vec![foreign])
            .read(&mut environment, &["name"])
            .await,
        Err(OrmError::AccessDenied { .. })
    ));
    assert!(matches!(
        environment
            .browse("res.partner", vec![foreign])
            .write(&mut environment, FieldValues::new().with("city", "Lima"))
            .await,
        Err(OrmError::AccessDenied { .. })
    ));
    let through_company =
        DomainParser::parse(&json!([["company_id.name", "=", "Second Co"]])).unwrap();
    assert!(
        environment
            .search("res.partner", &through_company, &SearchOptions::new())
            .await
            .unwrap()
            .is_empty()
    );
    let moved = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Planted")
                    .with("company_id", second),
            ],
        )
        .await;
    assert!(
        matches!(moved, Err(OrmError::AccessDenied { .. })),
        "a record cannot be created in a company the user is not in: {moved:?}"
    );
}

#[tokio::test]
async fn hidden_fields_cannot_be_grouped_ordered_or_summed() {
    let fixture = PermissionFixture::create("negative_hidden_grouping").await;
    let bob = internal_user(&fixture, "bob").await;
    let mut admin = fixture.superuser().await;
    admin
        .create(
            "crisol.field.access",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("field", "city")
                    .with("level", "hidden"),
            ],
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(bob).await;
    assert_field_denied(
        environment
            .read_group("res.partner", &Domain::all(), "city", &[])
            .await,
        "city",
    );
    assert_field_denied(
        environment
            .search(
                "res.partner",
                &Domain::all(),
                &SearchOptions::new().order("city desc"),
            )
            .await,
        "city",
    );
    assert_field_denied(
        environment
            .read_group(
                "res.partner",
                &Domain::condition("city", DomainOperator::Equal, json!("Lima")),
                "name",
                &[],
            )
            .await,
        "city",
    );
}
