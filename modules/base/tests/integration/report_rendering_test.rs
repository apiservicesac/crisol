use std::sync::Arc;

use base64::Engine;

use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_hooks::{JobHandler, JobRun, PdfEngines};
use crisol_loader::{DataFileLoader, LoadedIdentifiers};
use crisol_module_base::BaseModule;
use crisol_module_base::jobs::ReportBatch;
use crisol_module_base::services::{PrintedReport, ReportPrinting};
use crisol_orm::{DiskAttachmentStore, Environment, ModuleDataFile, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};

use crate::support::RecordingPdfEngine;

async fn print(
    environment: &mut Environment,
    converter: &str,
    ids: &[i64],
) -> Result<Json, String> {
    let printed = ReportPrinting::print(environment, "base.test_contact_card", converter, ids)
        .await
        .map_err(|error| error.to_string())?;
    Ok(match printed {
        PrintedReport::Queued { job_id } => json!({ "job_id": job_id }),
        PrintedReport::File(output) => json!({
            "content": base64::engine::general_purpose::STANDARD.encode(&output.content),
            "mimetype": output.mimetype,
            "filename": output.filename,
        }),
    })
}

#[tokio::test]
async fn reports_print_html_and_pdf_with_attachments() {
    let database = TestDatabase::with_modules("base_report_rendering", &[&BaseModule]).await;
    let filestore = std::env::temp_dir().join(format!("crisol-report-test-{}", std::process::id()));
    let engine = Arc::new(RecordingPdfEngine::default());
    let mut environment = database
        .company_environment()
        .await
        .with_services(|services| {
            PdfEngines::install(
                services.with_attachment_store(Arc::new(DiskAttachmentStore::new(&filestore))),
                engine.clone(),
            )
        });
    let file = ModuleDataFile::new(
        "views/test_report.xml",
        r#"<crisol>
            <template id="test_contact_card_template">
                <html><head><style>h1 { color: red; }</style></head><body>
                <t t-foreach="docs" t-as="doc">
                    <div class="header"><b t-field="doc.name"/></div>
                    <div class="article"><h1 t-field="doc.name"/><p t-out="report_type"/></div>
                    <div class="footer">Page <span class="page"/> / <span class="topage"/></div>
                </t>
                </body></html>
            </template>
            <record id="test_contact_card" model="ir.actions.report">
                <field name="name">Contact Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
                <field name="print_report_name">'Card %s' % object.name</field>
                <field name="attachment">'Card-' + object.name + '.pdf'</field>
                <field name="attachment_use" type="bool">True</field>
            </record>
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
    let ids = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new().with("name", "Ana"),
                FieldValues::new().with("name", "Luis"),
            ],
        )
        .await
        .unwrap()
        .ids()
        .to_vec();

    let html = print(&mut environment, "html", &ids).await.unwrap();
    assert_eq!(html["filename"], "Contact Card.html");
    assert!(
        String::from_utf8(base64_decode(html["content"].as_str().unwrap()))
            .unwrap()
            .starts_with("<!DOCTYPE html><html><head>")
    );
    assert_eq!(html["mimetype"], "text/html");

    let pdf = print(&mut environment, "pdf", &ids).await.unwrap();
    assert_eq!(pdf["mimetype"], "application/pdf");
    let rendered = engine.rendered();
    assert_eq!(rendered.len(), 2);
    assert!(
        rendered[0].body.contains("<h1>Ana</h1>"),
        "{}",
        rendered[0].body
    );
    assert!(rendered[0].body.contains("<p>pdf</p>"));
    assert!(rendered[0].body.contains("h1 { color: red; }"));
    assert!(
        rendered[1]
            .header
            .as_deref()
            .unwrap()
            .contains("<b>Luis</b>")
    );
    assert!(
        rendered[1]
            .footer
            .as_deref()
            .unwrap()
            .contains("class=\"topage\"")
    );
    assert_eq!(rendered[0].paper.width, 210.0);
    assert_eq!(rendered[0].paper.margin_top, 52.0);

    let content = base64_decode(pdf["content"].as_str().unwrap());
    let merged = lopdf::Document::load_mem(&content).unwrap();
    assert_eq!(merged.get_pages().len(), 2);

    let attachments = environment
        .search_read(
            "ir.attachment",
            &Domain::equal("res_model", json!("res.partner")),
            &["name", "res_id", "mimetype"],
            &SearchOptions::new().order(Order::by("id")),
        )
        .await
        .unwrap();
    let names: Vec<&str> = attachments
        .iter()
        .filter_map(|attachment| attachment.get("name").and_then(Value::as_text))
        .collect();
    assert_eq!(names, ["Card-Ana.pdf", "Card-Luis.pdf"]);

    let again = print(&mut environment, "pdf", &ids[..1]).await.unwrap();
    assert_eq!(again["filename"], "Card Ana.pdf");
    assert_eq!(engine.rendered().len(), 2, "the attachment is reloaded");
    std::fs::remove_dir_all(&filestore).ok();
}

#[tokio::test]
async fn pdf_reports_need_an_engine() {
    let database = TestDatabase::with_modules("base_report_without_engine", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let file = ModuleDataFile::new(
        "views/test_report.xml",
        r#"<crisol>
            <template id="test_contact_card_template"><p>Card</p></template>
            <record id="test_contact_card" model="ir.actions.report">
                <field name="name">Contact Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
            </record>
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
    let error = print(&mut environment, "pdf", &[1]).await.unwrap_err();
    assert!(error.contains("No PDF engine is configured"), "{error}");
    let html = print(&mut environment, "html", &[1]).await.unwrap();
    assert_eq!(
        base64_decode(html["content"].as_str().unwrap()),
        b"<p>Card</p>"
    );
}

fn base64_decode(text: &str) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .unwrap()
}

#[tokio::test]
async fn many_records_print_through_a_job() {
    let database = TestDatabase::with_modules("base_report_batch", &[&BaseModule]).await;
    let filestore =
        std::env::temp_dir().join(format!("crisol-report-batch-test-{}", std::process::id()));
    let engine = Arc::new(RecordingPdfEngine::default());
    let mut environment = database
        .company_environment()
        .await
        .with_services(|services| {
            PdfEngines::install(
                services.with_attachment_store(Arc::new(DiskAttachmentStore::new(&filestore))),
                engine.clone(),
            )
        });
    let file = ModuleDataFile::new(
        "views/test_report.xml",
        r#"<crisol>
            <template id="test_contact_card_template"><p t-foreach="docs" t-as="doc" t-out="doc.name"/></template>
            <record id="test_contact_card" model="ir.actions.report">
                <field name="name">Contact Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
            </record>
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
    let ids = environment
        .create(
            "res.partner",
            (0..21)
                .map(|number| FieldValues::new().with("name", format!("Contact {number}")))
                .collect(),
        )
        .await
        .unwrap()
        .ids()
        .to_vec();
    let queued = print(&mut environment, "pdf", &ids).await.unwrap();
    let job_id = queued["job_id"].as_i64().expect("a job prints them");
    assert!(engine.rendered().is_empty());
    let run = JobRun {
        job_id,
        arguments: environment
            .browse("crisol.job", vec![job_id])
            .read(&mut environment, &["arguments"])
            .await
            .unwrap()[0]
            .get("arguments")
            .map(Value::to_json)
            .unwrap(),
        attempt: 1,
        cron_id: None,
        last_call: None,
    };
    ReportBatch.run(&mut environment, &run).await.unwrap();
    assert_eq!(engine.rendered().len(), 21);
    let files = environment
        .search_read(
            "ir.attachment",
            &Domain::equal("res_model", json!("crisol.job"))
                .and(Domain::equal("res_id", json!(job_id))),
            &["name", "mimetype"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(files[0].get("name"), Some(&Value::from("Contact Card.pdf")));
    std::fs::remove_dir_all(&filestore).ok();
}
