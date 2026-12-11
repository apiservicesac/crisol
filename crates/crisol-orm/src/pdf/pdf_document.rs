use super::PdfPaper;

#[derive(Debug, Clone, PartialEq)]
pub struct PdfDocument {
    pub body: String,
    pub header: Option<String>,
    pub footer: Option<String>,
    pub paper: PdfPaper,
}
