use std::sync::Arc;

use crisol_core::{
    BoxFuture, FieldDefinition, FieldValues, ModelDefinition, ModelExtension, ModuleManifest,
};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{
    Environment, MethodDefinition, MethodExposure, MethodHandler, Module, NextMethod, OrmError,
    RecordSet, RegistryBuilder,
};
use serde_json::{Value as Json, json};
use sqlx::Row;

use crate::support::TestDatabase;

/// Answers the module that implemented it, then what the next link answers.
struct Trace(&'static str);

impl MethodHandler for Trace {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let mut trace = vec![json!(self.0)];
            if let Ok(Json::Array(rest)) = next.call(environment, records, arguments).await {
                trace.extend(rest);
            }
            Ok(Json::Array(trace))
        })
    }
}

/// An abstract `test.thread` inheriting `test.followable`, a model that
/// inherits it when declared and one that inherits it through an extension.
struct ThreadModule;

impl Module for ThreadModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("thread", "1.0.0", "Mixins")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.followable", "Followable")
                .abstract_model()
                .field(FieldDefinition::boolean("is_followed")),
        );
        registry.model(
            ModelDefinition::new("test.thread", "Thread")
                .abstract_model()
                .inherit("test.followable")
                .field(FieldDefinition::integer("message_count"))
                .field(FieldDefinition::char("name").string("Thread name")),
        );
        registry.model(
            ModelDefinition::new("test.ticket", "Ticket")
                .inherit("test.thread")
                .field(FieldDefinition::char("name").string("Subject").required()),
        );
        registry
            .model(ModelDefinition::new("test.note", "Note").field(FieldDefinition::char("name")));
        registry.extend(ModelExtension::new("test.note").inherit("test.thread"));
        registry.method(
            "test.thread",
            "message_post",
            MethodDefinition::new(Arc::new(Trace("thread")), MethodExposure::Write, "Post"),
        );
        registry.override_method("test.thread", "message_post", Arc::new(Trace("mixin")));
        registry.override_method("test.ticket", "message_post", Arc::new(Trace("ticket")));
    }
}

#[tokio::test]
async fn models_take_the_fields_of_the_abstract_models_they_inherit() {
    let database = TestDatabase::synchronized("mixin_fields", &[&ThreadModule], &["thread"]).await;
    let ticket = database.registry.model("test.ticket").unwrap();
    assert!(ticket.has_field("message_count"));
    assert!(ticket.has_field("is_followed"), "mixins of mixins come too");
    assert_eq!(
        ticket.field("name").unwrap().string,
        "Subject",
        "the model's own field wins"
    );
    assert_eq!(ticket.inherit, ["test.followable", "test.thread"]);
    assert!(ticket.inherits_from("test.followable"));
    let note = database.registry.model("test.note").unwrap();
    assert!(note.has_field("message_count"));
    assert!(note.inherits_from("test.thread"));
    assert!(database.registry.model("test.thread").is_err());

    let mut environment = database.environment().await;
    let rows = environment
        .fetch_all(SqlStatement::new(
            "SELECT count(*) FROM information_schema.tables WHERE table_name IN ('test_thread', 'test_followable')"
                .to_owned(),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
    assert_eq!(rows[0].get::<i64, _>(0), 0, "abstract models have no table");
    let notes = environment
        .create(
            "test.note",
            vec![
                FieldValues::new()
                    .with("name", "n")
                    .with("message_count", 3_i64),
            ],
        )
        .await
        .unwrap();
    let read = notes
        .read(&mut environment, &["message_count"])
        .await
        .unwrap();
    assert_eq!(read[0].get("message_count"), Some(&3_i64.into()));
}

#[tokio::test]
async fn models_take_the_methods_of_their_abstract_models_and_override_them() {
    let database = TestDatabase::synchronized("mixin_methods", &[&ThreadModule], &["thread"]).await;
    let mut environment = database.environment().await;
    let tickets = environment
        .create("test.ticket", vec![FieldValues::new().with("name", "t")])
        .await
        .unwrap();
    let trace = tickets
        .call(&mut environment, "message_post", json!({}))
        .await
        .unwrap();
    assert_eq!(trace, json!(["ticket", "mixin", "thread"]));
    let notes = environment
        .create("test.note", vec![FieldValues::new().with("name", "n")])
        .await
        .unwrap();
    let trace = notes
        .call(&mut environment, "message_post", json!({}))
        .await
        .unwrap();
    assert_eq!(trace, json!(["mixin", "thread"]));
}
