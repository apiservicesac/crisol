use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn the_composer_posts_on_each_record_and_notifies_the_recipients() {
    let fixture = MailFixture::create("mail_composer_send").await;
    let mut environment = fixture.superuser().await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let buyer = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "María Quispe")
                    .with("email", "maria@andina.example"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let wizard = environment
        .create(
            "mail.compose.message",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("res_ids", format!("[{customer}]"))
                    .with("subject", "Propuesta de colaboración")
                    .with("body", "<p>Hola María</p>")
                    .with("partner_ids", Value::Ids(vec![buyer])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let answer = environment
        .browse("mail.compose.message", vec![wizard])
        .call(&mut environment, "action_send_mail", json!({}))
        .await
        .unwrap();
    assert_eq!(answer["type"], "ir.actions.act_window_close");
    let messages = fixture
        .messages(&mut environment, "res.partner", customer)
        .await;
    let posted = messages
        .iter()
        .find(|message| message.get("body") == Some(&Value::from("<p>Hola María</p>")))
        .expect("the message is on the record");
    assert_eq!(posted.get("partner_ids"), Some(&Value::Ids(vec![buyer])));
    let message_id = posted.get("id").and_then(Value::as_integer).unwrap();
    let notified = fixture.notifications(&mut environment, message_id).await;
    assert!(
        notified
            .iter()
            .any(|(partner, kind, _, _)| *partner == buyer && kind == "email")
    );
}

#[tokio::test]
async fn templates_fill_the_composer_and_a_composition_becomes_a_template() {
    let fixture = MailFixture::create("mail_composer_template").await;
    let mut environment = fixture.superuser().await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let model_id = fixture
        .search(
            &mut environment,
            "ir.model",
            json!([["model", "=", "res.partner"]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    let template = environment
        .create(
            "mail.template",
            vec![
                FieldValues::new()
                    .with("name", "Propuesta")
                    .with("model_id", model_id)
                    .with("subject", "Propuesta para {{ object.name }}")
                    .with("body_html", "<p>Estimados <t t-out=\"object.name\"/></p>")
                    .with("partner_to", "{{ object.id }}"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let rendered = environment
        .browse("mail.compose.message", Vec::new())
        .call(
            &mut environment,
            "render_template",
            json!({ "template_id": template, "res_id": customer }),
        )
        .await
        .unwrap();
    assert_eq!(
        rendered,
        json!({
            "subject": "Propuesta para Andina Textiles",
            "body": "<p>Estimados Andina Textiles</p>",
            "partners": [[customer, "Andina Textiles"]],
            "attachments": [],
        })
    );

    let wizard = environment
        .create(
            "mail.compose.message",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("res_ids", format!("[{customer}]"))
                    .with("subject", "Seguimiento semanal")
                    .with("body", "<p>Les escribimos para…</p>"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let saved = environment
        .browse("mail.compose.message", vec![wizard])
        .call(&mut environment, "action_save_as_template", json!({}))
        .await
        .unwrap();
    let saved_id = saved["template_id"].as_i64().unwrap();
    let template = &environment
        .browse("mail.template", vec![saved_id])
        .read(&mut environment, &["name", "model", "body_html"])
        .await
        .unwrap()[0];
    assert_eq!(
        template.get("name"),
        Some(&Value::from("Seguimiento semanal"))
    );
    assert_eq!(template.get("model"), Some(&Value::from("res.partner")));
    assert_eq!(
        template.get("body_html"),
        Some(&Value::from("<p>Les escribimos para…</p>"))
    );

    let empty = environment
        .create(
            "mail.compose.message",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("res_ids", format!("[{customer}]")),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    assert!(
        environment
            .browse("mail.compose.message", vec![empty])
            .call(&mut environment, "action_send_mail", json!({}))
            .await
            .is_err(),
        "an empty message is refused"
    );
}

#[tokio::test]
async fn templates_attach_their_files_and_print_their_reports_for_the_record() {
    let fixture = MailFixture::create("mail_template_reports").await;
    let directory = std::env::temp_dir().join(format!(
        "crisol_mail_template_reports_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    let store = std::sync::Arc::new(crisol_orm::DiskAttachmentStore::new(directory));
    let mut environment = fixture
        .superuser()
        .await
        .with_services(|services| services.with_attachment_store(store));
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let model_id = environment
        .reference(&crisol_core::ExternalIdentifier::parse("base.model_res_partner").unwrap())
        .await
        .unwrap();
    let conditions = environment
        .create(
            "ir.attachment",
            vec![FieldValues::new().with("name", "Condiciones.pdf")],
        )
        .await
        .unwrap()
        .ids()[0];
    let file = crisol_orm::ModuleDataFile::new(
        "views/test_contact_card.xml",
        r#"<crisol>
            <template id="test_contact_card"><t t-foreach="docs" t-as="doc"><h1 t-field="doc.name"/></t></template>
            <record id="test_contact_card_report" model="ir.actions.report">
                <field name="name">Ficha</field>
                <field name="model">res.partner</field>
                <field name="report_name">mail.test_contact_card</field>
                <field name="report_type">qweb-html</field>
            </record>
        </crisol>"#,
    );
    crisol_loader::DataFileLoader::load(
        &mut environment,
        "mail",
        &file,
        &mut crisol_loader::LoadedIdentifiers::new(),
    )
    .await
    .unwrap();
    let card = environment
        .reference(
            &crisol_core::ExternalIdentifier::parse("mail.test_contact_card_report").unwrap(),
        )
        .await
        .unwrap();
    let template = environment
        .create(
            "mail.template",
            vec![
                FieldValues::new()
                    .with("name", "Bienvenida")
                    .with("model_id", model_id)
                    .with("subject", "Bienvenidos")
                    .with("email_to", "andina@example.com")
                    .with("attachment_ids", Value::Ids(vec![conditions]))
                    .with("report_template_ids", Value::Ids(vec![card])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let rendered = environment
        .browse("mail.compose.message", Vec::new())
        .call(
            &mut environment,
            "render_template",
            json!({ "template_id": template, "res_id": customer }),
        )
        .await
        .unwrap();
    let names: Vec<&str> = rendered["attachments"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|attachment| attachment["name"].as_str())
        .collect();
    assert_eq!(names.len(), 2, "{rendered}");
    assert!(names.contains(&"Condiciones.pdf"));
    assert!(
        names.iter().any(|name| name.ends_with(".html")),
        "{names:?}"
    );

    let mail_id = environment
        .browse("mail.template", vec![template])
        .call(&mut environment, "send_mail", json!({ "res_id": customer }))
        .await
        .unwrap()
        .as_i64()
        .unwrap();
    let mail = &environment
        .browse("mail.mail", vec![mail_id])
        .read(&mut environment, &["attachment_ids"])
        .await
        .unwrap()[0];
    let Some(Value::Ids(attached)) = mail.get("attachment_ids") else {
        panic!("no attachments");
    };
    assert_eq!(attached.len(), 2);
    assert!(attached.contains(&conditions));
}
