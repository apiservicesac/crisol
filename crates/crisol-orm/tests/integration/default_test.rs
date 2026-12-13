use std::sync::Arc;

use crate::support::TestDatabase;
use chrono::{NaiveDate, Utc};
use crisol_core::{
    BoxFuture, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{DefaultsProvider, Environment, Module, OrmError, RegistryBuilder};

struct StoredDefaults;

impl DefaultsProvider for StoredDefaults {
    fn defaults<'a>(
        &'a self,
        _environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(async move {
            Ok(match model {
                "project.task" => FieldValues::new()
                    .with("priority", 5)
                    .with("follower_ids", Value::Ids(vec![1])),
                _ => FieldValues::new(),
            })
        })
    }
}

struct ProjectModule;

impl Module for ProjectModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("project", "1.0.0", "Projects")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.company", "Company")
                .field(FieldDefinition::char("name").required()),
        );
        registry.model(
            ModelDefinition::new("test.user", "User")
                .field(FieldDefinition::char("name").required()),
        );
        registry.model(
            ModelDefinition::new("project.task", "Task")
                .owner("user_id")
                .company("company_id")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::many2one("user_id", "test.user").default_user())
                .field(FieldDefinition::many2one("company_id", "test.company").default_company())
                .field(FieldDefinition::date("date_start").default_today())
                .field(FieldDefinition::datetime("assigned_at").default_now())
                .field(FieldDefinition::char("lang").default_language())
                .field(FieldDefinition::char("tz").default_timezone())
                .field(FieldDefinition::integer("priority").default(1))
                .field(FieldDefinition::many2many(
                    "follower_ids",
                    "test.user",
                    "project_task_follower_rel",
                    "task_id",
                    "user_id",
                )),
        );
    }
}

struct StoredDefaultsModule;

impl Module for StoredDefaultsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("stored_defaults", "1.0.0", "Stored defaults").depends(&["project"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.defaults_provider(Arc::new(StoredDefaults));
    }
}

#[tokio::test]
async fn dynamic_defaults_come_from_the_environment() {
    let database =
        TestDatabase::synchronized("orm2_dynamic_defaults", &[&ProjectModule], &["project"]).await;
    let mut environment = database.environment().await;
    let company = environment
        .create(
            "test.company",
            vec![FieldValues::new().with("name", "Acme")],
        )
        .await
        .unwrap()
        .ids()[0];
    let user = environment
        .create("test.user", vec![FieldValues::new().with("name", "Ana")])
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();

    let before = Utc::now();
    let mut environment = database
        .environment()
        .await
        .with_context(|context| context.with_user(user).with_companies(vec![company]));
    let tasks = environment
        .create(
            "project.task",
            vec![
                FieldValues::new().with("name", "Plan"),
                FieldValues::new()
                    .with("name", "Ship")
                    .with("user_id", Value::Null)
                    .with(
                        "date_start",
                        Value::Date(NaiveDate::from_ymd_opt(2027, 1, 4).unwrap()),
                    ),
            ],
        )
        .await
        .unwrap();
    let rows = tasks
        .read(
            &mut environment,
            &[
                "user_id",
                "company_id",
                "date_start",
                "assigned_at",
                "priority",
            ],
        )
        .await
        .unwrap();
    assert_eq!(rows[0].get("user_id"), Some(&Value::Integer(user)));
    assert_eq!(rows[0].get("company_id"), Some(&Value::Integer(company)));
    let created_on = [before.date_naive(), Utc::now().date_naive()];
    assert!(
        matches!(rows[0].get("date_start"), Some(Value::Date(day)) if created_on.contains(day)),
        "today when the task was created, whichever side of midnight"
    );
    let Some(Value::DateTime(assigned_at)) = rows[0].get("assigned_at") else {
        panic!("assigned_at is set");
    };
    assert!(*assigned_at >= before - chrono::Duration::seconds(1));
    assert_eq!(rows[0].get("priority"), Some(&Value::Integer(1)));
    assert_eq!(
        rows[1].get("user_id"),
        Some(&Value::Null),
        "explicit values win"
    );
    assert_eq!(
        rows[1].get("date_start"),
        Some(&Value::Date(NaiveDate::from_ymd_opt(2027, 1, 4).unwrap()))
    );
    assert_eq!(rows[0].get("assigned_at"), rows[1].get("assigned_at"));
    environment.commit().await.unwrap();
}

#[tokio::test]
async fn without_user_or_company_dynamic_defaults_are_empty() {
    let database =
        TestDatabase::synchronized("orm2_defaults_anonymous", &[&ProjectModule], &["project"])
            .await;
    let mut environment = database.environment().await;
    let tasks = environment
        .create(
            "project.task",
            vec![FieldValues::new().with("name", "Plan")],
        )
        .await
        .unwrap();
    let row = &tasks
        .read(&mut environment, &["user_id", "company_id"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("user_id"), Some(&Value::Null));
    assert_eq!(row.get("company_id"), Some(&Value::Null));
}

#[tokio::test]
async fn today_follows_the_user_timezone() {
    let database =
        TestDatabase::synchronized("orm2_defaults_timezone", &[&ProjectModule], &["project"]).await;
    for timezone in ["Pacific/Kiritimati", "Pacific/Pago_Pago"] {
        let before = Utc::now();
        let mut environment = database
            .environment()
            .await
            .with_context(|context| context.with_timezone(timezone));
        let tasks = environment
            .create(
                "project.task",
                vec![FieldValues::new().with("name", "Plan")],
            )
            .await
            .unwrap();
        let row = &tasks.read(&mut environment, &["date_start"]).await.unwrap()[0];
        let offset_hours = if timezone == "Pacific/Kiritimati" {
            14
        } else {
            -11
        };
        let expected = [before, Utc::now()]
            .map(|moment| (moment + chrono::Duration::hours(offset_hours)).date_naive());
        assert!(
            matches!(row.get("date_start"), Some(Value::Date(day)) if expected.contains(day)),
            "{timezone}: today there when the task was created"
        );
    }
}

#[tokio::test]
async fn stored_defaults_override_field_defaults() {
    let database = TestDatabase::synchronized(
        "orm2_stored_defaults",
        &[&ProjectModule, &StoredDefaultsModule],
        &["stored_defaults"],
    )
    .await;
    let mut environment = database.environment().await;
    let users = environment
        .create(
            "test.user",
            vec![
                FieldValues::new().with("name", "Ana"),
                FieldValues::new().with("name", "Luis"),
            ],
        )
        .await
        .unwrap();
    let tasks = environment
        .create(
            "project.task",
            vec![
                FieldValues::new().with("name", "Plan"),
                FieldValues::new()
                    .with("name", "Ship")
                    .with("priority", 9)
                    .with("follower_ids", Value::Ids(vec![users.ids()[1]])),
            ],
        )
        .await
        .unwrap();
    let rows = tasks
        .read(&mut environment, &["priority", "follower_ids"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("priority"), Some(&Value::Integer(5)));
    assert_eq!(rows[1].get("priority"), Some(&Value::Integer(9)));
    assert_eq!(rows[0].get("follower_ids"), Some(&Value::Ids(vec![1])));
    assert_eq!(
        rows[1].get("follower_ids"),
        Some(&Value::Ids(vec![users.ids()[1]]))
    );
}

#[tokio::test]
async fn language_and_timezone_follow_the_user() {
    let database =
        TestDatabase::synchronized("orm2_defaults_language", &[&ProjectModule], &["project"]).await;
    let mut environment = database
        .environment()
        .await
        .with_context(|context| context.with_language("es_PE").with_timezone("America/Lima"));
    let tasks = environment
        .create(
            "project.task",
            vec![
                FieldValues::new().with("name", "Plan"),
                FieldValues::new()
                    .with("name", "Ship")
                    .with("lang", "en_US"),
            ],
        )
        .await
        .unwrap();
    let rows = tasks.read(&mut environment, &["lang", "tz"]).await.unwrap();
    assert_eq!(rows[0].get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(rows[0].get("tz"), Some(&Value::from("America/Lima")));
    assert_eq!(rows[1].get("lang"), Some(&Value::from("en_US")));

    let mut anonymous = database.environment().await;
    let tasks = anonymous
        .create(
            "project.task",
            vec![FieldValues::new().with("name", "Plan")],
        )
        .await
        .unwrap();
    let rows = tasks.read(&mut anonymous, &["lang", "tz"]).await.unwrap();
    assert_eq!(rows[0].get("lang"), Some(&Value::from("en_US")));
    assert_eq!(rows[0].get("tz"), Some(&Value::Null));
}
