use super::PdfPaper;

/// One document to print: its body as a complete HTML page, and the header
/// and footer repeated on each of its pages, as complete HTML pages too.
/// Page numbers go in elements of class `page` (this page) and `topage`
/// (the number of pages), as in Odoo's layouts. Every resource (styles,
/// fonts, images) is inside the HTML: engines load nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfDocument {
    pub body: String,
    pub header: Option<String>,
    pub footer: Option<String>,
    pub paper: PdfPaper,
}
