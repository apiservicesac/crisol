use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    BoxFuture, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{
    Environment, MethodDefinition, MethodExposure, MethodHandler, Module, NextMethod, OrmError,
    RecordSet, RegistryBuilder, SelectionResolver,
};

/// The languages of `x.language` as `[[code, name], ...]`, Odoo's `_lang_get`.
struct LanguageOptions;

impl MethodHandler for LanguageOptions {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        _arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let rows = environment
                .search_read(
                    "x.language",
                    &crisol_core::Domain::all(),
                    &["code", "name"],
                    &crisol_orm::SearchOptions::new().order("name"),
                )
                .await?;
            Ok(serde_json::Value::Array(
                rows.iter()
                    .map(|row| {
                        serde_json::json!([
                            row.get("code").map(Value::to_json),
                            row.get("name").map(Value::to_json)
                        ])
                    })
                    .collect(),
            ))
        })
    }
}

struct LanguageModule;

impl Module for LanguageModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("languages", "1.0.0", "Dynamic selections")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.language", "Language")
                .field(FieldDefinition::char("code"))
                .field(FieldDefinition::char("name")),
        );
        registry.model(
            ModelDefinition::new("x.contact", "Contact")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::selection_from("lang", "lang_get")),
        );
        registry.model(
            ModelDefinition::new("x.user", "User")
                .inherits("x.contact", "contact_id")
                .field(FieldDefinition::char("login")),
        );
        registry.method(
            "x.contact",
            "lang_get",
            MethodDefinition::new(
                Arc::new(LanguageOptions),
                MethodExposure::Private,
                "Installed languages",
            ),
        );
    }
}

#[tokio::test]
async fn dynamic_selections_take_their_options_from_a_method() {
    let database =
        TestDatabase::synchronized("orm2_selection_method", &[&LanguageModule], &["languages"])
            .await;
    let mut environment = database.environment().await;
    environment
        .create(
            "x.language",
            vec![
                FieldValues::new()
                    .with("code", "es_PE")
                    .with("name", "Spanish (PE)"),
                FieldValues::new()
                    .with("code", "en_US")
                    .with("name", "English (US)"),
            ],
        )
        .await
        .unwrap();
    let mut resolver = SelectionResolver::new();
    for model in ["x.contact", "x.user"] {
        let options = resolver
            .options(&mut environment, model, "lang")
            .await
            .unwrap();
        let values: Vec<(&str, &str)> = options
            .iter()
            .map(|option| (option.value.as_str(), option.label.as_str()))
            .collect();
        assert_eq!(
            values,
            [("en_US", "English (US)"), ("es_PE", "Spanish (PE)")],
            "{model}"
        );
    }

    let contacts = environment
        .create(
            "x.contact",
            vec![FieldValues::new().with("name", "Ann").with("lang", "es_PE")],
        )
        .await
        .unwrap();
    assert!(
        contacts
            .write(&mut environment, FieldValues::new().with("lang", "fr_FR"))
            .await
            .is_err()
    );
    assert!(
        environment
            .create(
                "x.user",
                vec![
                    FieldValues::new()
                        .with("name", "Bob")
                        .with("login", "bob")
                        .with("lang", "fr_FR")
                ],
            )
            .await
            .is_err(),
        "delegated values are checked on the parent"
    );
    environment
        .create(
            "x.user",
            vec![
                FieldValues::new()
                    .with("name", "Bob")
                    .with("login", "bob")
                    .with("lang", "en_US"),
            ],
        )
        .await
        .unwrap();
}
