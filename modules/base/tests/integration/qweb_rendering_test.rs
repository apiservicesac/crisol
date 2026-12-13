use crisol_core::{ExternalIdentifier, FieldValues};
use crisol_loader::{DataFileLoader, LoadedIdentifiers};
use crisol_module_base::BaseModule;
use crisol_module_base::services::QwebRendering;
use crisol_orm::{Environment, ModuleDataFile};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use crisol_testkit::TestDatabase;

async fn load(environment: &mut Environment, content: &str) {
    let file = ModuleDataFile::new("views/test_templates.xml", content);
    DataFileLoader::load(environment, "base", &file, &mut LoadedIdentifiers::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn templates_render_records_with_their_formats_and_extensions() {
    let database = TestDatabase::with_modules("base_qweb_rendering", &[&BaseModule]).await;
    let mut environment = database.company_environment().await;
    load(
        &mut environment,
        r#"<crisol>
            <template id="test_partner_card">
                <div class="card">
                    <h1 t-field="doc.name"/>
                    <p t-if="doc.city">City: <span t-field="doc.city"/></p>
                    <p>Type: <span t-field="doc.company_type"/></p>
                    <p t-out="format_amount(1234.5, res_company.currency_id)"/>
                    <ul><li t-foreach="doc.child_ids" t-as="child" t-out="child.name"/></ul>
                    <p t-field="doc.comment">No notes</p>
                    <t t-call="{{ name_template }}" name="doc.city"/>
                </div>
            </template>
            <template id="test_partner_name"><b t-out="name"/><t t-if="'company_id' in doc._fields">!</t></template>
            <template id="test_partner_card_extra" inherit_id="base.test_partner_card">
                <xpath expr="//h1" position="after"><small t-out="doc.parent_id.name or 'no parent'"/></xpath>
            </template>
        </crisol>"#,
    )
    .await;
    let parent = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Andes & Co")
                    .with("is_company", true)
                    .with("city", "Arequipa"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("parent_id", parent),
                FieldValues::new()
                    .with("name", "Luis")
                    .with("parent_id", parent),
            ],
        )
        .await
        .unwrap();
    let doc = QwebRecords::new("res.partner", vec![parent]);
    let name_template = environment
        .reference(&ExternalIdentifier::from_static("base.test_partner_name"))
        .await
        .unwrap();
    let html = QwebRendering::render(
        &mut environment,
        "base.test_partner_card",
        QwebScope::new()
            .with("doc", QwebValue::Records(doc.clone()))
            .with("name_template", QwebValue::Integer(name_template)),
        &[doc],
    )
    .await
    .unwrap();
    let compact: String = html.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
        compact,
        "<div class=\"card\"> <h1>Andes &amp; Co</h1><small>no parent</small> <p>City: <span>Arequipa</span></p> \
         <p>Type: <span>Company</span></p> <p>$\u{a0}1,234.50</p> <ul><li>Ana</li><li>Luis</li></ul> <p>No notes</p> <b>Arequipa</b>! </div>"
    );
}

#[tokio::test]
async fn errors_name_the_template_and_unknown_templates_are_refused() {
    let database = TestDatabase::with_modules("base_qweb_rendering_errors", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    load(
        &mut environment,
        r#"<crisol><template id="test_broken"><p t-out="doc.missing_field"/></template></crisol>"#,
    )
    .await;
    let scope = QwebScope::new().with(
        "doc",
        QwebValue::Records(QwebRecords::new("res.partner", vec![1])),
    );
    let error = QwebRendering::render(&mut environment, "base.test_broken", scope, &[])
        .await
        .unwrap_err();
    assert!(error.to_string().contains("missing_field"), "{error}");
    let error = QwebRendering::render(&mut environment, "base.nothing", QwebScope::new(), &[])
        .await
        .unwrap_err();
    assert!(error.to_string().contains("base.nothing"), "{error}");
    let subject = QwebRendering::render_inline(
        &mut environment,
        "Hello {{ user.name || 'nobody' }} from {{ res_company.name }}",
        QwebScope::new(),
    )
    .await
    .unwrap();
    assert_eq!(subject, "Hello nobody from ");
    let scope = QwebScope::new().with("name", QwebValue::from("Ana & Co"));
    let xml = QwebRendering::render_fragment(
        &mut environment,
        "body",
        "<p>Hi <t t-out=\"name\"/>,</p><p t-if=\"name\">bye</p>",
        scope.clone(),
    )
    .await
    .unwrap();
    assert_eq!(xml, "<p>Hi Ana &amp; Co,</p><p>bye</p>");
    let html = QwebRendering::render_fragment(
        &mut environment,
        "body",
        "<p>Hi <t t-out=\"name\"></t><br>see you</p>",
        scope,
    )
    .await
    .unwrap();
    assert_eq!(
        html, "<p>Hi Ana &amp; Co<br/>see you</p>",
        "HTML that is not XML"
    );
}

#[tokio::test]
async fn binary_fields_give_their_content_to_templates() {
    use base64::Engine;
    let database = TestDatabase::with_modules("base_qweb_binary", &[&BaseModule]).await;
    let filestore = std::env::temp_dir().join(format!("crisol-qweb-binary-{}", std::process::id()));
    let mut environment = database.environment().await.with_services(|services| {
        services.with_attachment_store(std::sync::Arc::new(crisol_orm::DiskAttachmentStore::new(
            &filestore,
        )))
    });
    let pixel = base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=")
        .unwrap();
    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new().with("logo", crisol_core::Value::Bytes(pixel)),
        )
        .await
        .unwrap();
    load(
        &mut environment,
        r#"<crisol><template id="test_logo"><img t-if="company.logo" t-att-src="image_data_uri(company.logo)"/></template></crisol>"#,
    )
    .await;
    let scope = QwebScope::new().with(
        "company",
        QwebValue::Records(QwebRecords::new("res.company", vec![1])),
    );
    let html = QwebRendering::render(&mut environment, "base.test_logo", scope, &[])
        .await
        .unwrap();
    assert!(
        html.starts_with("<img src=\"data:image/png;base64,iVBO"),
        "{html}"
    );
    std::fs::remove_dir_all(&filestore).ok();
}
