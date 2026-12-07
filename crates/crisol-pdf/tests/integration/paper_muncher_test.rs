use std::path::Path;

use crisol_orm::{PdfDocument, PdfEngine, PdfPaper};
use crisol_pdf::{PaperMuncherBinary, PaperMuncherPdfEngine};

/// The engine of the toolchain image (`docker/toolchain`); without it the
/// test is skipped, except in continuous integration (`CI` set), which
/// must test it.
fn engine() -> Option<PaperMuncherPdfEngine> {
    match PaperMuncherBinary::locate(None) {
        Ok(binary) => Some(PaperMuncherPdfEngine::new(binary)),
        Err(error) => {
            assert!(
                std::env::var("CI").is_err(),
                "CI must test Paper Muncher: {error}"
            );
            eprintln!("{error}: Paper Muncher is not tested");
            None
        }
    }
}

fn text_of(pdf: &[u8], page: u32) -> String {
    lopdf::Document::load_mem(pdf)
        .unwrap()
        .extract_text(&[page])
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[tokio::test]
async fn paper_muncher_prints_headers_footers_and_page_numbers() {
    let Some(engine) = engine() else {
        return;
    };
    let rows: String = (1..=80)
        .map(|row| format!("<tr><td>Line {row}</td></tr>"))
        .collect();
    let document = PdfDocument {
        body: format!(
            "<!DOCTYPE html><html><body><h1>Invoice</h1><img src=\"http://192.0.2.1/x.png\"/><table>{rows}</table></body></html>"
        ),
        header: Some(
            "<!DOCTYPE html><html><body><div style=\"font-size: 10px\">HEADER-ANDES</div></body></html>"
                .to_owned(),
        ),
        footer: Some(
            "<!DOCTYPE html><html><body><div style=\"font-size: 10px\">Page <span class=\"page\"></span> of <span class=\"topage\"></span></div></body></html>"
                .to_owned(),
        ),
        paper: PdfPaper::A4,
    };
    let pdf = engine.render(&document).await.unwrap();
    let parsed = lopdf::Document::load_mem(&pdf).unwrap();
    let pages = parsed.get_pages().len() as u32;
    assert!(pages >= 2, "{pages} pages");
    let first = text_of(&pdf, 1);
    assert!(first.starts_with("Invoice Line 1 Line 2 "), "{first}");
    assert!(first.contains("HEADER-ANDES"), "{first}");
    assert!(first.ends_with(&format!("Page 1 of {pages}")), "{first}");
    let last = text_of(&pdf, pages);
    assert!(last.contains("HEADER-ANDES"), "{last}");
    assert!(last.contains("Line 80"), "{last}");
    assert!(
        last.ends_with(&format!("Page {pages} of {pages}")),
        "{last}"
    );
}

#[tokio::test]
async fn paper_muncher_prints_the_paper_size() {
    let Some(engine) = engine() else {
        return;
    };
    let document = PdfDocument {
        body: "<!DOCTYPE html><html><body><p>Receipt</p></body></html>".to_owned(),
        header: None,
        footer: None,
        paper: PdfPaper {
            width: 80.0,
            height: 120.0,
            margin_top: 5.0,
            margin_bottom: 5.0,
            margin_left: 5.0,
            margin_right: 5.0,
        },
    };
    let pdf = engine.render(&document).await.unwrap();
    let parsed = lopdf::Document::load_mem(&pdf).unwrap();
    let page = parsed.get_pages()[&1];
    let media_box = parsed
        .get_dictionary(page)
        .unwrap()
        .get(b"MediaBox")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|value| {
            value
                .as_float()
                .unwrap_or_else(|_| value.as_i64().unwrap() as f32)
        })
        .collect::<Vec<_>>();
    let points = |millimetres: f32| millimetres / 25.4 * 72.0;
    assert!((media_box[2] - points(80.0)).abs() < 1.0, "{media_box:?}");
    assert!((media_box[3] - points(120.0)).abs() < 1.0, "{media_box:?}");
    assert_eq!(text_of(&pdf, 1), "Receipt");
}

#[tokio::test]
async fn paper_muncher_failures_are_errors() {
    let Some(engine) = engine() else {
        return;
    };
    let missing = PaperMuncherPdfEngine::new(Path::new("/nonexistent/paper-muncher").to_owned());
    let document = PdfDocument {
        body: "<p>Body</p>".to_owned(),
        header: None,
        footer: None,
        paper: PdfPaper::A4,
    };
    let error = missing.render(&document).await.unwrap_err().to_string();
    assert!(error.contains("cannot run Paper Muncher"), "{error}");
    let version = PaperMuncherBinary::version(engine.binary()).await.unwrap();
    assert!(version.starts_with("0."), "{version}");
    let error = PaperMuncherBinary::locate(Some(Path::new("/nonexistent/paper-muncher")))
        .unwrap_err()
        .to_string();
    assert!(error.contains("/nonexistent/paper-muncher"), "{error}");
}
