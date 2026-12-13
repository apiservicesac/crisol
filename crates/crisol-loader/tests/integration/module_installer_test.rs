use crisol_orm::SearchOptions;
use std::path::Path;
use std::sync::Arc;

use crisol_core::{Domain, ExternalIdentifier, FieldKind};
use crisol_loader::{AddonsDirectory, ModuleInstaller, ViewArchService};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, ExternalIdentifierStore, Module, RegistryBuilder};
use crisol_testkit::DisposableDatabase;
use crisol_views::XmlDocumentWriter;
use serde_json::json;

fn addons() -> Vec<crisol_loader::DeclarativeModule> {
    AddonsDirectory::scan(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addons"))
        .expect("addons load")
}

#[tokio::test]
async fn xml_module_extends_model_and_view_and_reinstall_updates() {
    let database = DisposableDatabase::create("loader").await;
    let pool = database.pool.clone();
    let addons = addons();
    let mut modules: Vec<&dyn Module> = vec![&BaseModule];
    modules.extend(addons.iter().map(|module| module as &dyn Module));
    let registry =
        Arc::new(RegistryBuilder::build(&modules, &["partner_note".to_owned()]).unwrap());
    let partner = registry.model("res.partner").unwrap();
    assert!(matches!(
        partner.field("x_note").unwrap().kind,
        FieldKind::Char
    ));
    assert_eq!(partner.modules(), ["base", "partner_note"]);

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    assert_eq!(report.modules, ["base", "partner_note"]);
    assert!(report.records_created > 0 && report.records_updated == 0);
    environment.commit().await.unwrap();

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    let again = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let protected = environment
        .search_count(
            "ir.model.data",
            &Domain::equal("noupdate", json!(true)),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        (again.records_created, again.records_updated),
        (
            0,
            report.records_created - usize::try_from(protected).unwrap()
        ),
        "updates write every record but the noupdate ones"
    );
    assert!(again.schema.is_unchanged());

    let arch = XmlDocumentWriter::write(
        &ViewArchService::resolve(
            &mut environment,
            &ExternalIdentifier::from_static("base.view_partner_form"),
        )
        .await
        .unwrap(),
    );
    let vat = arch.find("name=\"vat\"").unwrap();
    let note = arch.find("name=\"x_note\"").unwrap();
    let website = arch.find("name=\"website\"").unwrap();
    assert!(vat < note && note < website, "{arch}");
    assert!(
        arch.contains("&quot;op&quot;:&quot;not&quot;"),
        "invisible must be compiled to JSON: {arch}"
    );
}

async fn reflected_field(environment: &mut Environment, id: i64) -> crisol_core::FieldValues {
    environment
        .browse("ir.model.fields", vec![id])
        .read(
            environment,
            &["field_description", "help", "ttype", "write_date"],
        )
        .await
        .unwrap()
        .remove(0)
}

async fn identifiers(environment: &mut Environment, names: &[&str]) -> Vec<(String, i64)> {
    let mut found = Vec::new();
    for name in names {
        let identifier = ExternalIdentifier::parse(name).unwrap();
        if let Some(record) = ExternalIdentifierStore::lookup(environment, &identifier)
            .await
            .unwrap()
        {
            found.push((record.model, record.res_id));
        }
    }
    found
}

#[tokio::test]
async fn models_fields_and_options_are_reflected_with_their_identifiers() {
    let database = DisposableDatabase::create("loader_reflection").await;
    let pool = database.pool.clone();
    let addons = addons();
    let mut modules: Vec<&dyn Module> = vec![&BaseModule];
    modules.extend(addons.iter().map(|module| module as &dyn Module));
    let registry =
        Arc::new(RegistryBuilder::build(&modules, &["partner_note".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let found = identifiers(
        &mut environment,
        &[
            "base.model_res_partner",
            "partner_note.model_res_partner",
            "base.field_res_partner__city",
            "base.field_res_users__login",
            "partner_note.field_res_partner__x_note",
            "base.selection__res_country__name_position__before",
        ],
    )
    .await;
    let models: Vec<&str> = found.iter().map(|(model, _)| model.as_str()).collect();
    assert_eq!(
        models,
        [
            "ir.model",
            "ir.model",
            "ir.model.fields",
            "ir.model.fields",
            "ir.model.fields",
            "ir.model.fields.selection"
        ]
    );
    assert_eq!(
        found[0].1, found[1].1,
        "one record, an identifier per module"
    );
    assert!(
        identifiers(&mut environment, &["base.field_res_partner__x_note"])
            .await
            .is_empty(),
        "base does not define the note"
    );
    let note = found[4].1;
    let row = reflected_field(&mut environment, note).await;
    assert_eq!(
        row.get("field_description"),
        Some(&crisol_core::Value::from("Internal note"))
    );
    assert_eq!(row.get("ttype"), Some(&crisol_core::Value::from("char")));
    environment.commit().await.unwrap();

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let again = reflected_field(&mut environment, note).await;
    assert_eq!(
        again.get("write_date"),
        row.get("write_date"),
        "unchanged fields are not written again"
    );
    let catalog = crisol_loader::TranslationCatalog::from_modules(&modules).unwrap();
    crisol_loader::LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_PE".to_owned(), "es_ES".to_owned()],
        crisol_loader::TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap();
    environment.context_mut().set_language("es_PE");
    let peruvian = reflected_field(&mut environment, note).await;
    assert_eq!(
        peruvian.get("field_description"),
        Some(&crisol_core::Value::from("Apunte interno"))
    );
    assert_eq!(
        peruvian.get("help"),
        Some(&crisol_core::Value::from("Nota breve para el equipo"))
    );
    environment.context_mut().set_language("es_ES");
    let spanish = reflected_field(&mut environment, note).await;
    assert_eq!(
        spanish.get("field_description"),
        Some(&crisol_core::Value::from("Nota interna"))
    );
}

#[tokio::test]
async fn base_alone_has_no_note() {
    let registry = RegistryBuilder::build(&[&BaseModule], &["base".to_owned()]).unwrap();
    assert!(!registry.model("res.partner").unwrap().has_field("x_note"));
    for model in ["ir.module.module", "ir.model.data", "ir.ui.view"] {
        assert!(registry.model(model).is_ok(), "{model}");
    }
}

#[test]
fn templates_of_data_files_are_records_of_the_view_model() {
    assert_eq!(
        crisol_views::DataRecord::VIEW_MODEL,
        crisol_loader::View::NAME
    );
}
