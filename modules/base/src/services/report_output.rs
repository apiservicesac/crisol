/// A printed report: its content, type and file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportOutput {
    pub content: Vec<u8>,
    pub mimetype: String,
    pub filename: String,
}
