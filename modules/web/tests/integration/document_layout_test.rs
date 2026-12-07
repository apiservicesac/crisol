use crisol_core::{FieldValues, Value};

use crate::support::WebFixture;

#[tokio::test]
async fn the_wizard_previews_the_layout_and_saves_it_to_the_company() {
    let fixture = WebFixture::create("web_document_layout").await;
    let mut environment = fixture.environment().await;
    let opened = environment
        .onchange("base.document.layout", FieldValues::new(), None)
        .await
        .unwrap();
    assert_eq!(opened.get("company_id"), Some(&Value::Integer(1)));
    let light = WebFixture::reference(&mut environment, "web.report_layout_standard").await;
    assert_eq!(opened.get("report_layout_id"), Some(&Value::Integer(light)));
    let preview = opened.get("preview").and_then(Value::as_text).unwrap();
    assert!(preview.contains("Invoice INV/2026/00001"), "{preview}");
    assert!(preview.contains("o_report_layout_standard"), "{preview}");

    let bold = WebFixture::reference(&mut environment, "web.report_layout_bold").await;
    let bold_view = WebFixture::reference(&mut environment, "web.external_layout_bold").await;
    let mut form = opened.clone();
    form.insert("report_layout_id", Value::Integer(bold));
    form.insert("primary_color", Value::from("#123456"));
    let changed = environment
        .onchange(
            "base.document.layout",
            form.clone(),
            Some("report_layout_id"),
        )
        .await
        .unwrap();
    assert_eq!(
        changed.get("external_report_layout_id"),
        Some(&Value::Integer(bold_view))
    );
    let preview = changed.get("preview").and_then(Value::as_text).unwrap();
    assert!(preview.contains("o_report_layout_bold"), "{preview}");
    assert!(preview.contains("#123456"), "{preview}");
    let company = environment
        .browse("res.company", vec![1])
        .read(
            &mut environment,
            &["external_report_layout_id", "primary_color"],
        )
        .await
        .unwrap();
    assert_eq!(
        company[0].get("primary_color"),
        Some(&Value::Null),
        "only previewed"
    );

    environment
        .create(
            "base.document.layout",
            vec![
                FieldValues::new()
                    .with("company_id", 1)
                    .with("report_layout_id", bold)
                    .with("external_report_layout_id", bold_view)
                    .with("primary_color", "#123456"),
            ],
        )
        .await
        .unwrap();
    let company = environment
        .browse("res.company", vec![1])
        .read(
            &mut environment,
            &["external_report_layout_id", "primary_color"],
        )
        .await
        .unwrap();
    assert_eq!(
        company[0].get("external_report_layout_id"),
        Some(&Value::Integer(bold_view))
    );
    assert_eq!(
        company[0].get("primary_color"),
        Some(&Value::from("#123456"))
    );
}
