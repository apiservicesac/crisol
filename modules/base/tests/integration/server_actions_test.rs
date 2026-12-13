use crisol_core::{Domain, FieldValues, Value};
use crisol_loader::{ReflectedField, ReflectedModel};
use crisol_module_base::BaseModule;
use crisol_module_base::models::{BaseGroups, ServerAction};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::{PermissionEngine, UserContextLoader};
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};

async fn model_id(environment: &mut Environment, model: &str) -> i64 {
    environment
        .search(
            ReflectedModel::NAME,
            &Domain::equal("model", json!(model)),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0]
}

async fn field_id(environment: &mut Environment, model: &str, field: &str) -> i64 {
    environment
        .search(
            ReflectedField::NAME,
            &Domain::equal("model", json!(model)).and(Domain::equal("name", json!(field))),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0]
}

async fn action(environment: &mut Environment, values: FieldValues) -> i64 {
    let partner = model_id(environment, "res.partner").await;
    environment
        .create(ServerAction::NAME, vec![values.with("model_id", partner)])
        .await
        .unwrap()
        .ids()[0]
}

async fn run(environment: &mut Environment, action: i64, ids: &[i64]) -> Result<Json, OrmError> {
    environment
        .browse(ServerAction::NAME, vec![action])
        .call(
            environment,
            "run",
            json!({ "active_model": "res.partner", "active_ids": ids }),
        )
        .await
}

async fn partners(environment: &mut Environment, names: &[&str]) -> Vec<i64> {
    let rows = names
        .iter()
        .map(|name| FieldValues::new().with("name", *name))
        .collect();
    environment
        .create("res.partner", rows)
        .await
        .unwrap()
        .ids()
        .to_vec()
}

async fn text(environment: &mut Environment, model: &str, id: i64, field: &str) -> Value {
    environment
        .browse(model, vec![id])
        .read(environment, &[field])
        .await
        .unwrap()[0]
        .get(field)
        .cloned()
        .unwrap_or(Value::Null)
}

#[tokio::test]
async fn an_update_action_writes_the_value_on_every_record() {
    let database = TestDatabase::with_modules("base_server_action_update", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let city = field_id(&mut environment, "res.partner", "city").await;
    let update = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Move to Cusco")
            .with("state", "object_write")
            .with("update_field_id", city)
            .with("value", "Cusco"),
    )
    .await;
    let ids = partners(&mut environment, &["Andina Textiles", "Café Altura"]).await;
    assert_eq!(
        run(&mut environment, update, &ids).await.unwrap(),
        json!(false)
    );
    for id in ids {
        assert_eq!(
            text(&mut environment, "res.partner", id, "city").await,
            Value::from("Cusco")
        );
    }
}

#[tokio::test]
async fn a_create_action_links_the_new_record_and_a_duplicate_copies_one() {
    let database = TestDatabase::with_modules("base_server_action_create", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let tags = model_id(&mut environment, "res.partner.category").await;
    let category = field_id(&mut environment, "res.partner", "category_id").await;
    let create = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Tag as priority")
            .with("state", "object_create")
            .with("crud_model_id", tags)
            .with("value", "Priority")
            .with("link_field_id", category),
    )
    .await;
    let ids = partners(&mut environment, &["Andina Textiles"]).await;
    run(&mut environment, create, &ids).await.unwrap();
    let Value::Ids(linked) = text(&mut environment, "res.partner", ids[0], "category_id").await
    else {
        panic!("no tags");
    };
    assert_eq!(linked.len(), 1);
    assert_eq!(
        text(&mut environment, "res.partner.category", linked[0], "name").await,
        Value::from("Priority")
    );

    let partner_model = model_id(&mut environment, "res.partner").await;
    let source = partners(&mut environment, &["Template contact"]).await[0];
    let duplicate = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Copy the template contact")
            .with("state", "object_copy")
            .with("crud_model_id", partner_model)
            .with("resource_id", source),
    )
    .await;
    run(&mut environment, duplicate, &[]).await.unwrap();
    let found = environment
        .search_count(
            "res.partner",
            &Domain::equal("name", json!("Template contact")),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(found, 2);
}

#[tokio::test]
async fn a_multi_action_runs_its_children_in_sequence() {
    let database = TestDatabase::with_modules("base_server_action_multi", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let city = field_id(&mut environment, "res.partner", "city").await;
    let first = action(
        &mut environment,
        FieldValues::new()
            .with("name", "First")
            .with("sequence", 1)
            .with("state", "object_write")
            .with("update_field_id", city)
            .with("value", "Lima"),
    )
    .await;
    let second = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Second")
            .with("sequence", 2)
            .with("state", "object_write")
            .with("update_field_id", city)
            .with("value", "Arequipa"),
    )
    .await;
    let multi = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Both")
            .with("state", "multi")
            .with("child_ids", Value::Ids(vec![second, first])),
    )
    .await;
    let ids = partners(&mut environment, &["Andina Textiles"]).await;
    run(&mut environment, multi, &ids).await.unwrap();
    assert_eq!(
        text(&mut environment, "res.partner", ids[0], "city").await,
        Value::from("Arequipa")
    );
}

#[tokio::test]
async fn contextual_actions_and_the_rules_of_who_runs_them() {
    let database = TestDatabase::with_modules("base_server_action_rules", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let city = field_id(&mut environment, "res.partner", "city").await;
    let system = environment.reference(&BaseGroups::SYSTEM).await.unwrap();
    let guarded = action(
        &mut environment,
        FieldValues::new()
            .with("name", "Administrators only")
            .with("state", "object_write")
            .with("update_field_id", city)
            .with("value", "Lima")
            .with("group_ids", Value::Ids(vec![system])),
    )
    .await;
    environment
        .browse(ServerAction::NAME, vec![guarded])
        .call(&mut environment, "create_action", json!({}))
        .await
        .unwrap();
    let bound = text(
        &mut environment,
        ServerAction::NAME,
        guarded,
        "binding_model_id",
    )
    .await;
    assert_eq!(
        bound.as_integer(),
        Some(model_id(&mut environment, "res.partner").await)
    );

    let company = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let ana = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ana Ruiz")
                    .with("login", "ana")
                    .with("company_id", company)
                    .with("company_ids", Value::Ids(vec![company])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let ids = partners(&mut environment, &["Andina Textiles"]).await;
    environment.commit().await.unwrap();

    let mut setup = database.environment().await;
    let user = UserContextLoader::load(&mut setup, ana).await.unwrap();
    let policy = PermissionEngine::new()
        .policy(&mut setup, &user)
        .await
        .unwrap();
    let mut as_ana = user.enter(database.environment().await, policy);
    assert!(
        run(&mut as_ana, guarded, &ids).await.is_err(),
        "only administrators run it"
    );
    let wrong_model = as_ana
        .browse(ServerAction::NAME, vec![guarded])
        .call(
            &mut as_ana,
            "run",
            json!({ "active_model": "res.users", "active_ids": [ana] }),
        )
        .await;
    assert!(wrong_model.is_err());
    assert!(
        as_ana
            .browse(ServerAction::NAME, vec![guarded])
            .call(&mut as_ana, "unlink_action", json!({}))
            .await
            .is_err(),
        "users cannot change the Actions menu"
    );
}
