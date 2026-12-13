use crisol_core::{ExternalIdentifier, Value};
use crisol_loader::{DataFileLoader, LoadedIdentifiers};
use crisol_module_base::BaseModule;
use crisol_orm::ModuleDataFile;
use crisol_testkit::TestDatabase;

#[tokio::test]
async fn templates_are_qweb_views_without_model() {
    let database = TestDatabase::with_modules("base_qweb_views", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let file = ModuleDataFile::new(
        "views/report_templates.xml",
        r#"<crisol>
            <template id="report_greeting" name="Greeting">
                <p>Hello <t t-out="name"/> !</p>
            </template>
            <template id="report_greeting_extra" inherit_id="base.report_greeting">
                <xpath expr="//p" position="after"><p>Bye</p></xpath>
            </template>
        </crisol>"#,
    );
    DataFileLoader::load(
        &mut environment,
        "base",
        &file,
        &mut LoadedIdentifiers::new(),
    )
    .await
    .unwrap();
    let template = environment
        .reference(&ExternalIdentifier::from_static("base.report_greeting"))
        .await
        .unwrap();
    let extension = environment
        .reference(&ExternalIdentifier::from_static(
            "base.report_greeting_extra",
        ))
        .await
        .unwrap();
    let views = environment
        .browse("ir.ui.view", vec![template, extension])
        .read(&mut environment, &["type", "model", "mode", "arch_db"])
        .await
        .unwrap();
    assert_eq!(views[0].get("type"), Some(&Value::from("qweb")));
    assert_eq!(views[0].get("model"), Some(&Value::Null));
    assert_eq!(
        views[0].get("arch_db"),
        Some(&Value::from(
            "<t t-name=\"report_greeting\">\n                <p>Hello <t t-out=\"name\"/> !</p>\n            </t>"
        ))
    );
    assert_eq!(views[1].get("mode"), Some(&Value::from("extension")));
}
