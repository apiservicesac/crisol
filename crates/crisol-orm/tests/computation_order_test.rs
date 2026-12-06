mod support;

use std::sync::Arc;

use crisol_core::{
    CrisolError, FieldComputer, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest,
    Value,
};
use crisol_orm::{Module, RegistryBuilder};
use support::TestDatabase;

/// Copies a text field, in upper case.
struct Upper(&'static str);

impl FieldComputer for Upper {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get(self.0)
            .and_then(Value::as_text)
            .map_or(Value::Null, |text| {
                Value::from(format!("{}!", text.to_uppercase()))
            }))
    }
}

struct OrderModule;

impl Module for OrderModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("ordered", "1.0.0", "Computation order")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.tag", "Tag")
                .field(
                    FieldDefinition::char("loud")
                        .computed(&["upper"], Arc::new(Upper("upper")))
                        .store(),
                )
                .field(
                    FieldDefinition::char("upper")
                        .computed(&["name"], Arc::new(Upper("name")))
                        .store(),
                )
                .field(FieldDefinition::char("name")),
        );
    }
}

#[tokio::test]
async fn computed_fields_follow_the_fields_they_depend_on() {
    let database =
        TestDatabase::synchronized("orm2_computation_order", &[&OrderModule], &["ordered"]).await;
    let schema = database.registry.model("x.tag").unwrap();
    let order: Vec<&str> = schema
        .same_record_computed_fields()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(
        order,
        ["upper", "loud"],
        "declared loud first, computed last"
    );

    let mut environment = database.environment().await;
    let tags = environment
        .create("x.tag", vec![FieldValues::new().with("name", "vip")])
        .await
        .unwrap();
    let rows = tags.read(&mut environment, &["loud"]).await.unwrap();
    assert_eq!(rows[0].get("loud"), Some(&Value::from("VIP!!")));
    tags.write(&mut environment, FieldValues::new().with("name", "new"))
        .await
        .unwrap();
    let rows = tags.read(&mut environment, &["loud"]).await.unwrap();
    assert_eq!(rows[0].get("loud"), Some(&Value::from("NEW!!")));
}
