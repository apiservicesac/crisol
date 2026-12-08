use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::FieldValues;
use crisol_module_base::services::ReportRenderer;
use crisol_orm::{DiskAttachmentStore, Environment};
use crisol_pdf::{PaperMuncherBinary, PaperMuncherPdfEngine};

use crate::support::WebFixture;

/// A logo of 240 × 72 pixels.
const LOGO: &str = "iVBORw0KGgoAAAANSUhEUgAAAPAAAABICAIAAABHru/dAAAA8UlEQVR42u3ZQQ3AIBBFwfUDBrhUQ80hodWBs1ZEkwKbefkKYG4bj5So8AQCWgJaAloCWkBLQEtAS5NAj1bWny8U0AIaaAENtIAGWkBLQAtooAU00AIaaAEtoIEW0NuBrsdpmQY0BEADbUADbUADbUADDTTQBjTQBjTQBrRLoVwKJaAFNNACGmgBDbSAloAW0EALaKAFNNACWkADLaA3A92v2/4c0EADDTTQQANtQANtQAMNNNBAAw000EADbUC7FMqlEGgBDbSAloAW0EALaKAFNNACWkADLaCBFtBAaxZoCWgJaAloCWgBLQEtAS197QXE4cZW0VNVQgAAAABJRU5ErkJggg==";

/// The text of a page, its words joined by single spaces.
fn text_of(pdf: &lopdf::Document, page: u32) -> String {
    pdf.extract_text(&[page])
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn print(environment: &mut Environment, partner: i64) -> lopdf::Document {
    let output = ReportRenderer::render(environment, "web.test_invoice", &[partner], "pdf")
        .await
        .unwrap();
    lopdf::Document::load_mem(&output.content).unwrap()
}

/// Every layout prints a document of several pages with Paper Muncher: the
/// header and footer on each page with its number, the table's header
/// repeated, every line once, the totals after them and a forced page
/// break. Skipped without Paper Muncher, except in continuous integration.
#[tokio::test]
async fn every_layout_prints_a_long_invoice_with_paper_muncher() {
    let binary = match PaperMuncherBinary::locate(None) {
        Ok(binary) => binary,
        Err(error) => {
            assert!(
                std::env::var("CI").is_err(),
                "CI must test Paper Muncher: {error}"
            );
            eprintln!("{error}: layouts are not printed");
            return;
        }
    };
    let fixture = WebFixture::create("web_report_print").await;
    let filestore = std::env::temp_dir().join(format!("crisol-web-print-{}", std::process::id()));
    let mut environment = fixture.environment().await.with_services(|services| {
        services
            .with_attachment_store(Arc::new(DiskAttachmentStore::new(&filestore)))
            .with_pdf_engine(Arc::new(PaperMuncherPdfEngine::new(binary)))
    });
    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new()
                .with("logo", STANDARD.decode(LOGO).unwrap())
                .with("report_header", "<p>Furniture since 1990</p>")
                .with("report_footer", "<p>BCP 191-2345678-0-11</p>")
                .with("primary_color", "#875a7b")
                .with("secondary_color", "#2c3e50"),
        )
        .await
        .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Andes Trading")],
        )
        .await
        .unwrap()
        .ids()[0];

    for layout in [
        "web.external_layout_standard",
        "web.external_layout_boxed",
        "web.external_layout_bold",
        "web.external_layout_striped",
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
        let pdf = print(&mut environment, partner).await;
        let pages = pdf.get_pages().len() as u32;
        assert!(pages >= 2, "{layout}: {pages} pages");
        let mut lines = Vec::new();
        for page in 1..=pages {
            let text = text_of(&pdf, page);
            assert!(text.contains("My Company"), "{layout} page {page}: {text}");
            assert!(
                text.contains(&format!("Page {page} / {pages}")),
                "{layout} page {page}: {text}"
            );
            assert!(
                text.contains("BCP 191-2345678-0-11"),
                "{layout} page {page}: {text}"
            );
            assert!(
                page == pages || text.contains("Description Quantity Unit Price Amount"),
                "{layout} page {page}: {text}"
            );
            lines.extend(
                text.split("Product line ")
                    .skip(1)
                    .filter_map(|rest| rest.split(' ').next()?.parse::<u32>().ok()),
            );
        }
        assert_eq!(
            lines,
            (1..=WebFixture::INVOICE_LINES).collect::<Vec<_>>(),
            "{layout}"
        );
        let first = text_of(&pdf, 1);
        assert!(first.contains("Andes Trading"), "{layout}: {first}");
        assert!(first.contains("INV/2026/00042"), "{layout}: {first}");
        let totals = text_of(&pdf, pages - 1);
        assert!(totals.contains("Total S/ 121363.00"), "{layout}: {totals}");
        let last = text_of(&pdf, pages);
        assert!(last.contains("Payment terms: 30 days."), "{layout}: {last}");
        assert!(!last.contains("Product line"), "a page break: {last}");
    }
    std::fs::remove_dir_all(&filestore).ok();
}
