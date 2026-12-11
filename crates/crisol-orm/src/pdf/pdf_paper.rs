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
    pub const A4: Self = Self {
        width: 210.0,
        height: 297.0,
        margin_top: 40.0,
        margin_bottom: 20.0,
        margin_left: 7.0,
        margin_right: 7.0,
    };
}
