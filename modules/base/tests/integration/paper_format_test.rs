use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_testkit::TestDatabase;

#[tokio::test]
async fn paper_formats_give_their_printed_page_and_refuse_two_sizes() {
    let database = TestDatabase::with_modules("base_paper_format", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let euro = environment
        .reference(&ExternalIdentifier::from_static("base.paperformat_euro"))
        .await
        .unwrap();
    let company = environment
        .browse("res.company", vec![1])
        .read(&mut environment, &["paperformat_id"])
        .await
        .unwrap();
    assert_eq!(
        company[0].get("paperformat_id"),
        Some(&Value::Integer(euro))
    );
    let formats = environment
        .create(
            "report.paperformat",
            vec![
                FieldValues::new()
                    .with("name", "Letter landscape")
                    .with("format", "Letter")
                    .with("orientation", "Landscape"),
                FieldValues::new()
                    .with("name", "Ticket")
                    .with("format", "custom")
                    .with("page_width", 80)
                    .with("page_height", 200)
                    .with("orientation", "Portrait"),
            ],
        )
        .await
        .unwrap();
    let sizes = formats
        .read(&mut environment, &["print_page_width", "print_page_height"])
        .await
        .unwrap();
    assert_eq!(sizes[0].get("print_page_width"), Some(&Value::Float(279.4)));
    assert_eq!(
        sizes[0].get("print_page_height"),
        Some(&Value::Float(215.9))
    );
    assert_eq!(sizes[1].get("print_page_width"), Some(&Value::Float(80.0)));
    let error = environment
        .create(
            "report.paperformat",
            vec![
                FieldValues::new()
                    .with("name", "Both")
                    .with("format", "A4")
                    .with("page_width", 80),
            ],
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("not both"), "{error}");
}

#[tokio::test]
async fn reports_bind_to_models_and_list_under_their_paper_format() {
    let database = TestDatabase::with_modules("base_report_actions", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let euro = environment
        .reference(&ExternalIdentifier::from_static("base.paperformat_euro"))
        .await
        .unwrap();
    let partner_model = environment
        .reference(&ExternalIdentifier::from_static("base.model_res_partner"))
        .await
        .unwrap();
    let report = environment
        .create(
            "ir.actions.report",
            vec![
                FieldValues::new()
                    .with("name", "Contact Card")
                    .with("model", "res.partner")
                    .with("report_name", "base.contact_card")
                    .with("paperformat_id", euro)
                    .with("binding_model_id", partner_model),
            ],
        )
        .await
        .unwrap();
    let values = report
        .read(&mut environment, &["report_type", "binding_type"])
        .await
        .unwrap();
    assert_eq!(values[0].get("report_type"), Some(&Value::from("qweb-pdf")));
    assert_eq!(values[0].get("binding_type"), Some(&Value::from("report")));
    let paper = environment
        .browse("report.paperformat", vec![euro])
        .read(&mut environment, &["report_ids"])
        .await
        .unwrap();
    assert_eq!(
        paper[0].get("report_ids"),
        Some(&Value::Ids(report.ids().to_vec()))
    );
}
