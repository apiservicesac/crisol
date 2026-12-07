use crisol_orm::{PdfDocument, PdfEngine, PdfPaper};
use crisol_pdf::ChromiumPdfEngine;

/// Needs a running Chromium (`make pdf-up`, then
/// `CRISOL_TEST_PDF_ENGINE_URL=http://127.0.0.1:9222 make test`); skipped
/// without one, except in continuous integration (`CI` set), which must
/// test it.
#[tokio::test]
async fn chromium_prints_headers_footers_and_page_numbers() {
    let Ok(endpoint) = std::env::var("CRISOL_TEST_PDF_ENGINE_URL") else {
        assert!(
            std::env::var("CI").is_err(),
            "CI must test Chromium: start crisol-pdf and set CRISOL_TEST_PDF_ENGINE_URL"
        );
        eprintln!("CRISOL_TEST_PDF_ENGINE_URL is not set: Chromium is not tested");
        return;
    };
    let engine = ChromiumPdfEngine::new(&endpoint);
    let rows: String = (1..=80)
        .map(|row| format!("<tr><td>Line {row}</td></tr>"))
        .collect();
    let document = PdfDocument {
        body: format!(
            "<!DOCTYPE html><html><body><h1>Invoice</h1><img src=\"http://192.0.2.1/x.png\"/><table>{rows}</table></body></html>"
        ),
        header: Some("<div style=\"font-size: 10px\">HEADER-ANDES</div>".to_owned()),
        footer: Some(
            "<div style=\"font-size: 10px\">Page <span class=\"page\"></span> of <span class=\"topage\"></span></div>"
                .to_owned(),
        ),
        paper: PdfPaper::A4,
    };
    let pdf = engine.render(&document).await.unwrap();
    let parsed = lopdf::Document::load_mem(&pdf).unwrap();
    let pages = parsed.get_pages().len() as u32;
    assert!(pages >= 2, "{pages} pages");
    let last = parsed
        .extract_text(&[pages])
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(last.contains("HEADER-ANDES"), "{last}");
    assert!(last.contains(&format!("Page {pages} of {pages}")), "{last}");
    let again = engine.render(&document).await.unwrap();
    assert!(again.starts_with(b"%PDF"));
}
