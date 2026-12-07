use crisol_orm::{PdfDocument, PdfPaper};
use crisol_pdf::ChromiumPrintSettings;

#[test]
fn documents_become_chromium_print_parameters() {
    let document = PdfDocument {
        body: "<p>Body</p>".to_owned(),
        header: None,
        footer: Some(
            "<div>Page <span class=\"page\"></span> / <span class=\"topage\"></span></div>"
                .to_owned(),
        ),
        paper: PdfPaper::A4,
    };
    let params = ChromiumPrintSettings::params(&document);
    assert_eq!(params.paper_width, Some(210.0 / 25.4));
    assert_eq!(params.margin_top, Some(40.0 / 25.4));
    assert_eq!(params.display_header_footer, Some(true));
    assert_eq!(params.header_template.as_deref(), Some("<span></span>"));
    assert_eq!(
        params.footer_template.as_deref(),
        Some(
            "<div>Page <span class=\"page pageNumber\"></span> / <span class=\"topage totalPages\"></span></div>"
        )
    );
    let plain = ChromiumPrintSettings::params(&PdfDocument {
        footer: None,
        ..document
    });
    assert_eq!(plain.display_header_footer, None);
}
