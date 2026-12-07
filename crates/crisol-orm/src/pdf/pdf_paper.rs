/// The page a document prints on, in millimetres: its size (already turned
/// for landscape) and its margins. The header and the footer of a
/// document print inside the top and bottom margins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PdfPaper {
    pub width: f64,
    pub height: f64,
    pub margin_top: f64,
    pub margin_bottom: f64,
    pub margin_left: f64,
    pub margin_right: f64,
}

impl PdfPaper {
    /// A4 portrait with Odoo's default margins.
    pub const A4: PdfPaper = PdfPaper {
        width: 210.0,
        height: 297.0,
        margin_top: 40.0,
        margin_bottom: 20.0,
        margin_left: 7.0,
        margin_right: 7.0,
    };
}
