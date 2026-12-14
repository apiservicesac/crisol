use std::sync::Arc;

use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base_import::BaseImportModule;
use crisol_orm::{AttachmentStore, DiskAttachmentStore, Environment};
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};

const CSV: &str = "Name;Email;Country;Is a Company;City\n\
Andina Textiles;ventas@andina.example;base.pe;sí;Arequipa\n\
Café Selva;contacto@cafeselva.example;Peru;no;La Merced\n\
Sin país;nadie@example.com;Atlántida;no;\n";

async fn upload(
    environment: &mut Environment,
    store: &Arc<DiskAttachmentStore>,
    name: &str,
    content: &[u8],
) -> i64 {
    let checksum = store.store(content).await.unwrap();
    environment
        .create(
            "ir.attachment",
            vec![
                FieldValues::new()
                    .with("name", name)
                    .with("checksum", checksum)
                    .with("file_size", i64::try_from(content.len()).unwrap()),
            ],
        )
        .await
        .unwrap()
        .ids()[0]
}

#[tokio::test]
async fn csv_files_match_their_columns_and_report_each_row_before_importing() {
    let database =
        TestDatabase::with_modules("base_import_csv", &[&BaseModule, &BaseImportModule]).await;
    let store = Arc::new(DiskAttachmentStore::new(
        std::env::temp_dir().join(format!("crisol-import-{}", std::process::id())),
    ));
    let mut environment = database
        .company_environment()
        .await
        .with_services(|services| services.with_attachment_store(store.clone()));
    let attachment = upload(&mut environment, &store, "contactos.csv", CSV.as_bytes()).await;
    let call = async |environment: &mut Environment, method: &str, extra: Json| {
        let mut arguments = json!({ "res_model": "res.partner", "attachment_id": attachment, "options": { "separator": ";" } });
        for (key, value) in extra.as_object().unwrap() {
            arguments[key] = value.clone();
        }
        environment
            .browse("base_import.import", Vec::new())
            .call(environment, method, arguments)
            .await
    };
    let preview = call(&mut environment, "parse_preview", json!({}))
        .await
        .unwrap();
    assert_eq!(preview["row_count"], 3);
    assert_eq!(
        preview["matches"],
        json!(["name", "email", "country_id", "is_company", "city"]),
        "{preview}"
    );
    assert_eq!(preview["preview"][0][0], "Andina Textiles");

    let fields = preview["matches"].clone();
    let tested = call(
        &mut environment,
        "execute_import",
        json!({ "fields": fields, "dryrun": true }),
    )
    .await
    .unwrap();
    let messages = tested["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1, "{tested}");
    assert_eq!(messages[0]["row"], 4);
    assert_eq!(messages[0]["field"], "country_id");
    assert_eq!(
        selva_count(&mut environment).await,
        0,
        "a test imports nothing"
    );

    let mut columns = fields.as_array().unwrap().clone();
    columns[2] = Json::Null;
    let imported = call(
        &mut environment,
        "execute_import",
        json!({ "fields": columns, "dryrun": false }),
    )
    .await
    .unwrap();
    assert_eq!(imported["messages"], json!([]), "{imported}");
    assert_eq!(imported["ids"].as_array().unwrap().len(), 3);
    assert_eq!(selva_count(&mut environment).await, 1);
    let andina = environment
        .browse("res.partner", vec![imported["ids"][0].as_i64().unwrap()])
        .read(&mut environment, &["is_company", "city"])
        .await
        .unwrap();
    assert_eq!(andina[0].get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(andina[0].get("city"), Some(&Value::from("Arequipa")));
}

async fn selva_count(environment: &mut Environment) -> i64 {
    environment
        .search_count(
            "res.partner",
            &crisol_core::Domain::equal("email", json!("contacto@cafeselva.example")),
            &crisol_orm::SearchOptions::new(),
        )
        .await
        .unwrap()
}
