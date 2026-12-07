use std::sync::{Arc, Mutex};

use crisol_core::{
    BoxFuture, FieldDefinition, FieldValues, ModelDefinition, ModelExtension, ModuleManifest,
};
use crisol_orm::{Environment, ModelSchema, Module, OrmError, RecordObserver, RegistryBuilder};

use crate::support::TestDatabase;

/// Writes down what it is told, with the previous values of tracked fields.
struct EventLog {
    events: Arc<Mutex<Vec<String>>>,
}

impl RecordObserver for EventLog {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name == "test.tracked"
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        schema
            .fields()
            .iter()
            .filter(|field| field.tracking.is_some())
            .map(|field| field.name.clone())
            .collect()
    }

    fn created<'a>(
        &'a self,
        _environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            self.events
                .lock()
                .unwrap()
                .push(format!("created {model} {}", ids.len()));
            Ok(())
        })
    }

    fn written<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            for record in previous {
                let fields: Vec<String> = record
                    .iter()
                    .map(|(name, value)| format!("{name}={}", value.to_json()))
                    .collect();
                self.events.lock().unwrap().push(format!(
                    "written [{}] with {}",
                    fields.join(" "),
                    values.len()
                ));
            }
            Ok(())
        })
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let still_there = environment
                .browse(model, ids.to_vec())
                .read(environment, &["id"])
                .await?;
            self.events
                .lock()
                .unwrap()
                .push(format!("unlinking {}", still_there.len()));
            Ok(())
        })
    }
}

struct TrackedModule {
    events: Arc<Mutex<Vec<String>>>,
}

impl Module for TrackedModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("tracked", "1.0.0", "Observed records")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.tracked", "Tracked")
                .field(FieldDefinition::char("name").tracking(1))
                .field(FieldDefinition::char("city"))
                .field(FieldDefinition::char("note")),
        );
        registry.extend(ModelExtension::new("test.tracked").tracking("city", 2));
        registry.record_observer(Arc::new(EventLog {
            events: self.events.clone(),
        }));
    }
}

#[tokio::test]
async fn observers_see_creations_previous_values_and_deletions() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let module = TrackedModule {
        events: events.clone(),
    };
    let database = TestDatabase::synchronized("record_observer", &[&module], &["tracked"]).await;
    let schema = database.registry.model("test.tracked").unwrap();
    assert_eq!(schema.field("city").unwrap().tracking, Some(2));
    let mut environment = database.environment().await;
    let records = environment
        .create(
            "test.tracked",
            vec![
                FieldValues::new().with("name", "a").with("city", "Lima"),
                FieldValues::new().with("name", "b"),
            ],
        )
        .await
        .unwrap();
    records
        .write(
            &mut environment,
            FieldValues::new().with("city", "Cusco").with("note", "x"),
        )
        .await
        .unwrap();
    records.unlink(&mut environment).await.unwrap();
    let ids = records.ids();
    assert_eq!(
        *events.lock().unwrap(),
        vec![
            "created test.tracked 2".to_owned(),
            format!("written [city=\"Lima\" id={}] with 2", ids[0]),
            format!("written [city=false id={}] with 2", ids[1]),
            "unlinking 2".to_owned(),
        ]
    );
}
