use crisol_core::{FieldValues, Value};
use crisol_module_base::services::ReportHtmlParts;

use crate::support::WebFixture;

#[tokio::test]
async fn documents_print_in_the_company_layout() {
    let fixture = WebFixture::create("web_report_layout").await;
    let mut environment = fixture.environment().await;
    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new()
                .with("report_header", "<p>Building since 1990</p>")
                .with("report_footer", "<p>Bank 123-456</p>")
                .with("primary_color", "#aa3300"),
        )
        .await
        .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Ana & Co")],
        )
        .await
        .unwrap()
        .ids()[0];

    let html = WebFixture::print(&mut environment, partner).await;
    assert!(html.contains("<html lang=\"en-US\">"), "{html}");
    assert!(
        html.contains("o_report_layout_standard o_company_1_layout"),
        "{html}"
    );
    assert!(html.contains("color: #aa3300"), "the company's colors");
    let parts = ReportHtmlParts::split(&html);
    let header = parts.header.unwrap();
    assert!(header.contains("Building since 1990"), "{header}");
    let footer = parts.footer.unwrap();
    assert!(footer.contains("Bank 123-456"), "{footer}");
    assert!(footer.contains("<span class=\"page\"></span>"), "{footer}");
    assert!(
        parts.article.contains("<address>Ana &amp; Co</address>"),
        "{}",
        parts.article
    );
    assert!(
        parts.article.contains("My Company"),
        "the company's address"
    );
    assert!(parts.head.contains("<style>"));

    for (layout, class) in [
        ("web.external_layout_boxed", "o_report_layout_boxed"),
        ("web.external_layout_bold", "o_report_layout_bold"),
        ("web.external_layout_striped", "o_report_layout_striped"),
    ] {
        let view = WebFixture::reference(&mut environment, layout).await;
        environment
            .browse("res.company", vec![1])
            .write(
                &mut environment,
                FieldValues::new().with("external_report_layout_id", view),
            )
            .await
            .unwrap();
        let html = WebFixture::print(&mut environment, partner).await;
        assert!(html.contains(class), "{layout}: {html}");
    }
    let layouts = environment
        .search_read(
            "report.layout",
            &crisol_core::Domain::all(),
            &["name"],
            &crisol_orm::SearchOptions::new().order("sequence"),
        )
        .await
        .unwrap();
    let names: Vec<&str> = layouts
        .iter()
        .filter_map(|layout| layout.get("name").and_then(Value::as_text))
        .collect();
    assert_eq!(names, ["Light", "Boxed", "Bold", "Striped"]);
}
