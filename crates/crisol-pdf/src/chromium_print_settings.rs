use chromiumoxide::cdp::browser_protocol::page::PrintToPdfParams;
use crisol_orm::PdfDocument;

/// How a document becomes Chromium's `Page.printToPDF` parameters: the
/// paper in inches, the header and footer as templates printed in the
/// margins, with Odoo's page number classes (`page`, `topage`) turned
/// into Chromium's (`pageNumber`, `totalPages`).
pub struct ChromiumPrintSettings;

impl ChromiumPrintSettings {
    pub const MILLIMETRES_PER_INCH: f64 = 25.4;
    /// What Chromium prints where there is no header or footer: nothing.
    pub const EMPTY_TEMPLATE: &'static str = "<span></span>";

    pub fn params(document: &PdfDocument) -> PrintToPdfParams {
        let inches = |millimetres: f64| millimetres / Self::MILLIMETRES_PER_INCH;
        let paper = &document.paper;
        let mut params = PrintToPdfParams::builder()
            .print_background(true)
            .prefer_css_page_size(false)
            .paper_width(inches(paper.width))
            .paper_height(inches(paper.height))
            .margin_top(inches(paper.margin_top))
            .margin_bottom(inches(paper.margin_bottom))
            .margin_left(inches(paper.margin_left))
            .margin_right(inches(paper.margin_right))
            .build();
        if document.header.is_some() || document.footer.is_some() {
            params.display_header_footer = Some(true);
            params.header_template = Some(Self::template(document.header.as_deref()));
            params.footer_template = Some(Self::template(document.footer.as_deref()));
        }
        params
    }

    /// A header or footer as Chromium's template.
    pub fn template(html: Option<&str>) -> String {
        match html {
            None => Self::EMPTY_TEMPLATE.to_owned(),
            Some(html) => html
                .replace("class=\"page\"", "class=\"page pageNumber\"")
                .replace("class=\"topage\"", "class=\"topage totalPages\""),
        }
    }
}
