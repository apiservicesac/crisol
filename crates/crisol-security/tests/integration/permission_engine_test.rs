use crate::support::{PartnerReview, PermissionFixture};
use crisol_core::{Domain, FieldValues};
use crisol_orm::{Operation, OrmError, SearchOptions};
use crisol_security::UserContextLoader;

#[tokio::test]
async fn grants_are_ored_restrictions_and_prohibitions_always_win() {
    let fixture = PermissionFixture::create("permissions_combination").await;
    let mut admin = fixture.superuser().await;
    let lima_group = fixture.group(&mut admin, "Lima").await;
    let cusco_group = fixture.group(&mut admin, "Cusco").await;
    let ana = fixture
        .user(&mut admin, "ana", vec![lima_group, cusco_group])
        .await;
    let partners = fixture
        .partners(&mut admin, &["Lima", "Cusco", "Tacna", "Lima"])
        .await;
    admin
        .browse("res.partner", vec![partners[3]])
        .write(&mut admin, FieldValues::new().with("name", "Secret Lima"))
        .await
        .unwrap();
    for (group, city) in [(lima_group, "Lima"), (cusco_group, "Cusco")] {
        fixture
            .grant(
                &mut admin,
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("group_id", group)
                    .with("operations", "read")
                    .with("domain", format!("[[\"city\", \"=\", \"{city}\"]]")),
            )
            .await;
    }
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let mut expected = vec![partners[0], partners[1], partners[3]];
    expected.sort();
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        expected,
        "grants are ORed"
    );
    assert!(matches!(
        environment
            .browse("res.partner", vec![partners[0]])
            .write(&mut environment, FieldValues::new().with("city", "Puno"))
            .await,
        Err(OrmError::OperationDenied { .. })
    ));
    drop(environment);

    let mut admin = fixture.superuser().await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "restrict")
                .with("operations", "read")
                .with("domain", "[[\"name\", \"not ilike\", \"secret\"]]"),
        )
        .await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "deny")
                .with("user_id", ana)
                .with("operations", "read")
                .with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[0]],
        "the restriction and the prohibition remove records any grant gives"
    );
    let denied = environment
        .browse("res.partner", vec![partners[1]])
        .read(&mut environment, &["name"])
        .await
        .unwrap_err();
    assert!(matches!(denied, OrmError::AccessDenied { .. }), "{denied}");

    let mut admin = fixture.superuser().await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "deny")
                .with("group_id", lima_group)
                .with("operations", "read"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert!(matches!(
        environment
            .search("res.partner", &Domain::all(), &SearchOptions::new())
            .await,
        Err(OrmError::OperationDenied { .. })
    ));
}

#[tokio::test]
async fn scopes_company_own_and_related() {
    let fixture = PermissionFixture::create("permissions_scopes").await;
    let mut admin = fixture.superuser().await;
    let group = fixture.group(&mut admin, "Seller").await;
    let ana = fixture.user(&mut admin, "ana", vec![group]).await;
    let luis = fixture.user(&mut admin, "luis", vec![group]).await;
    let rosa = fixture.user(&mut admin, "rosa", vec![group]).await;
    let other_company = admin
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "Other")
                    .with("currency_id", 1),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let mine = admin
        .create("res.partner", vec![FieldValues::new().with("name", "Mine")])
        .await
        .unwrap()
        .ids()[0];
    admin.commit().await.unwrap();
    let mut created = Vec::new();
    for user in [ana, luis, rosa] {
        let mut environment = fixture
            .superuser()
            .await
            .with_context(|context| context.with_user(user));
        created.push(
            environment
                .create(
                    "res.partner",
                    vec![
                        FieldValues::new()
                            .with("name", format!("By {user}"))
                            .with("company_id", 1),
                    ],
                )
                .await
                .unwrap()
                .ids()[0],
        );
        environment.commit().await.unwrap();
    }
    let mut admin = fixture.superuser().await;
    let elsewhere = admin
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Elsewhere")
                    .with("company_id", other_company),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let child = admin
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Contact of Ana's")
                    .with("parent_id", created[0]),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let all: Vec<i64> = [created.clone(), vec![mine, elsewhere, child]].concat();
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", group)
                .with("operations", "read")
                .with("scope", "own"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[0]],
        "own"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "company"))
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    let mut expected: Vec<i64> = [created.clone(), vec![mine, child]].concat();
    expected.sort();
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        expected,
        "company: current company or none"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "own"))
        .await
        .unwrap();
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", group)
                .with("operations", "read")
                .with("scope", "related")
                .with("related_field", "parent_id"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[0], child],
        "related: the contact follows its company"
    );
}

#[tokio::test]
async fn field_access_hides_and_protects_fields_by_specificity() {
    let fixture = PermissionFixture::create("permissions_fields").await;
    let mut admin = fixture.superuser().await;
    let group = fixture.group(&mut admin, "Seller").await;
    let manager_group = fixture.group(&mut admin, "Manager").await;
    let ana = fixture.user(&mut admin, "ana", vec![group]).await;
    let boss = fixture
        .user(&mut admin, "boss", vec![group, manager_group])
        .await;
    let partner = fixture.partners(&mut admin, &["Lima"]).await[0];
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", group)
                .with("operations", "read,write"),
        )
        .await;
    for (field, level, subject) in [
        ("vat", "hidden", None),
        ("vat", "editable", Some(("group_id", manager_group))),
        ("city", "readonly", Some(("group_id", group))),
        ("city", "editable", Some(("group_id", manager_group))),
        ("city", "hidden", Some(("user_id", boss))),
    ] {
        let mut values = FieldValues::new()
            .with("model", "res.partner")
            .with("field", field)
            .with("level", level);
        if let Some((subject_field, id)) = subject {
            values = values.with(subject_field, id);
        }
        admin
            .create("crisol.field.access", vec![values])
            .await
            .unwrap();
    }
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let records = environment
        .browse("res.partner", vec![partner])
        .read(&mut environment, &["name", "vat", "city"])
        .await
        .unwrap();
    assert!(records[0].get("vat").is_none() && records[0].get("city").is_some());
    assert!(matches!(
        environment.browse("res.partner", vec![partner]).write(&mut environment, FieldValues::new().with("city", "Cusco")).await,
        Err(OrmError::FieldAccessDenied { ref field, .. }) if field == "city"
    ));
    environment
        .browse("res.partner", vec![partner])
        .write(&mut environment, FieldValues::new().with("name", "Renamed"))
        .await
        .unwrap();
    drop(environment);

    let mut environment = fixture.as_user(boss).await;
    let records = environment
        .browse("res.partner", vec![partner])
        .read(&mut environment, &[])
        .await
        .unwrap();
    assert!(
        records[0].get("vat").is_some(),
        "the group entry wins over everyone's"
    );
    assert!(
        records[0].get("city").is_none(),
        "the user's own entry wins over their groups'"
    );
}

#[tokio::test]
async fn named_actions_need_their_own_operation() {
    let fixture = PermissionFixture::create("permissions_named_actions").await;
    let mut admin = fixture.superuser().await;
    let seller = fixture.group(&mut admin, "Seller").await;
    let ana = fixture.user(&mut admin, "ana", vec![seller]).await;
    let partner = fixture.partners(&mut admin, &["Lima"]).await[0];
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", seller)
                .with("operations", "read,write"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let records = environment.browse("res.partner", vec![partner]);
    assert!(
        matches!(
            records
                .call(&mut environment, PartnerReview::METHOD, serde_json::Value::Null)
                .await,
            Err(OrmError::OperationDenied { ref operation, .. }) if operation.code() == "review"
        ),
        "a named action needs its own operation, not write"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", seller)
                .with("operations", "review"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    let reviewed = environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            PartnerReview::METHOD,
            serde_json::Value::Null,
        )
        .await
        .unwrap();
    assert_eq!(reviewed, serde_json::json!(1));
}

#[tokio::test]
async fn permission_changes_invalidate_the_cache_and_checks_keep_their_budget() {
    let fixture = PermissionFixture::create("permissions_cache").await;
    let mut admin = fixture.superuser().await;
    let group = fixture.group(&mut admin, "Seller").await;
    let manager = fixture
        .reference(&mut admin, "base.group_erp_manager")
        .await;
    let ana = fixture.user(&mut admin, "ana", vec![group]).await;
    let root = fixture.user(&mut admin, "root", vec![manager]).await;
    let partners = fixture.partners(&mut admin, &["Lima", "Cusco"]).await;
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", group)
                .with("operations", "read")
                .with("domain", "[[\"city\", \"=\", \"Lima\"]]"),
        )
        .await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "removed.model")
                .with("operations", "read"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[0]]
    );
    drop(environment);
    let mut environment = fixture.as_user(ana).await;
    let before = environment.query_count();
    fixture.visible_partners(&mut environment, &partners).await;
    assert!(
        environment.query_count() - before <= 1,
        "a cached rule costs nothing but the search"
    );
    let before = environment.query_count();
    environment
        .browse("res.partner", vec![partners[0]])
        .read(&mut environment, &["name"])
        .await
        .unwrap();
    assert!(
        environment.query_count() - before <= 1,
        "the read checks the rules in its own SELECT"
    );
    drop(environment);

    let mut manager_environment = fixture.as_user(root).await;
    manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await
        .unwrap();
    let invalid = manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"no_such_field\", \"=\", 1]]"),
        )
        .await;
    assert!(
        invalid.is_err(),
        "domains are validated when written, and only the written permissions: \
         a grant of a model that is gone does not block the first write"
    );
    drop(manager_environment);

    let mut manager_environment = fixture.as_user(root).await;
    manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await
        .unwrap();
    manager_environment.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[1]],
        "the change is seen at once"
    );
}

#[tokio::test]
async fn a_permission_that_cannot_be_read_refuses_instead_of_being_skipped() {
    let fixture = PermissionFixture::create("sec_unreadable").await;
    let mut admin = fixture.superuser().await;
    let group = fixture.group(&mut admin, "Seller").await;
    let ana = fixture.user(&mut admin, "ana", vec![group]).await;
    let readable = FieldValues::new()
        .with("model", "res.partner")
        .with("group_id", group)
        .with("operations", "read");
    fixture.grant(&mut admin, readable.clone()).await;
    for broken in [
        readable.clone().with("operations", "Read"),
        readable.clone().with("domain", "[["),
        readable.clone().with("scope", "related"),
    ] {
        let broken = fixture
            .grant(&mut admin, broken.with("effect", "deny"))
            .await;
        let user = UserContextLoader::load(&mut admin, ana).await.unwrap();
        let policy = fixture.engine.policy(&mut admin, &user).await.unwrap();
        admin.set_access_policy(Some(policy));
        let error = admin
            .check_operation("res.partner", &Operation::Read)
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("permission `test permission`"),
            "{error}"
        );
        admin.set_access_policy(None);
        admin
            .browse("crisol.grant", vec![broken])
            .unlink(&mut admin)
            .await
            .unwrap();
    }
}
