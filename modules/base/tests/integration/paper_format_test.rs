use crisol_core::{FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_testkit::TestDatabase;

#[tokio::test]
async fn paper_formats_give_their_printed_page_and_refuse_two_sizes() {
    let database = TestDatabase::with_base("base_paper_format").await;
    let mut environment = database.environment().await;
    let euro = XmlReferences::record_id(&mut environment, "base.paperformat_euro")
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
