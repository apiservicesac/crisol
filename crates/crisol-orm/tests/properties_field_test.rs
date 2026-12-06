mod support;

use crisol_core::typed::{FromFieldValue, Properties};
use crisol_core::{
    DomainParser, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::sql::JsonValueReader;
use crisol_orm::{Module, RegistryBuilder, SearchOptions};
use serde_json::json;
use support::TestDatabase;

struct LeadModule;

impl Module for LeadModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("lead", "1.0.0", "Leads")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("crm.lead", "Lead")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::properties("lead_properties")),
        );
    }
}

#[tokio::test]
async fn properties_store_a_json_object() {
    let database = TestDatabase::synchronized("orm2_properties", &[&LeadModule], &["lead"]).await;
    let mut environment = database.environment().await;
    let leads = environment
        .create(
            "crm.lead",
            vec![
                FieldValues::new().with("name", "Acme").with(
                    "lead_properties",
                    Value::Json(json!({"budget": 1200, "source": "web"})),
                ),
                FieldValues::new().with("name", "Beta"),
            ],
        )
        .await
        .unwrap();
    let rows = leads
        .read(&mut environment, &["lead_properties"])
        .await
        .unwrap();
    let properties = Properties::from_field_value(rows[0].get("lead_properties").unwrap()).unwrap();
    assert_eq!(properties.get("budget"), Some(&json!(1200)));
    assert_eq!(
        Properties::from_field_value(rows[1].get("lead_properties").unwrap()).unwrap(),
        Properties::default()
    );

    let error = leads
        .write(
            &mut environment,
            FieldValues::new().with("lead_properties", Value::Json(json!([1, 2]))),
        )
        .await;
    assert!(error.is_err(), "only objects are accepted");

    let with_properties = DomainParser::parse(&json!([["lead_properties", "!=", false]])).unwrap();
    let found = environment
        .search("crm.lead", &with_properties, &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), &leads.ids()[..1]);
    let compared = DomainParser::parse(&json!([["lead_properties", "=", {"a": 1}]])).unwrap();
    assert!(
        environment
            .search("crm.lead", &compared, &SearchOptions::new())
            .await
            .is_err()
    );
}

#[test]
fn api_json_must_be_an_object() {
    let kind = crisol_core::FieldKind::Properties;
    assert!(JsonValueReader::read(&kind, &json!({"a": 1})).is_ok());
    assert_eq!(
        JsonValueReader::read(&kind, &json!(false)).unwrap(),
        Value::Null
    );
    assert!(JsonValueReader::read(&kind, &json!("text")).is_err());
}
