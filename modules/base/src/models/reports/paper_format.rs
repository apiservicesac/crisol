use crisol_core::typed::One2many;
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_macros::{methods, model};

use crate::models::{PaperPrintHeight, PaperPrintWidth, PaperSize, ReportAction};

/// `report.paperformat`: the paper a report prints on, its orientation
/// and its margins in millimetres.
#[model(
    name = "report.paperformat",
    description = "Paper Format Config",
    order = "name"
)]
pub struct PaperFormat {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(string = "Default paper format?")]
    pub default: bool,
    #[field(
        string = "Paper size",
        help = "Select Proper Paper size",
        selection = [
            ("A0", "A0 841 x 1189 mm"),
            ("A1", "A1 594 x 841 mm"),
            ("A2", "A2 420 x 594 mm"),
            ("A3", "A3 297 x 420 mm"),
            ("A4", "A4 210 x 297 mm, 8.26 x 11.69 inches"),
            ("A5", "A5 148 x 210 mm"),
            ("A6", "A6 105 x 148 mm"),
            ("A7", "A7 74 x 105 mm"),
            ("A8", "A8 52 x 74 mm"),
            ("A9", "A9 37 x 52 mm"),
            ("B0", "B0 1000 x 1414 mm"),
            ("B1", "B1 707 x 1000 mm"),
            ("B2", "B2 500 x 707 mm"),
            ("B3", "B3 353 x 500 mm"),
            ("B4", "B4 250 x 353 mm"),
            ("B5", "B5 176 x 250 mm, 6.93 x 9.84 inches"),
            ("B6", "B6 125 x 176 mm"),
            ("B7", "B7 88 x 125 mm"),
            ("B8", "B8 62 x 88 mm"),
            ("B9", "B9 33 x 62 mm"),
            ("B10", "B10 31 x 44 mm"),
            ("C5E", "C5E 163 x 229 mm"),
            ("Comm10E", "Comm10E 105 x 241 mm, U.S. Common 10 Envelope"),
            ("DLE", "DLE 110 x 220 mm"),
            ("Executive", "Executive 7.5 x 10 inches, 190.5 x 254 mm"),
            ("Folio", "Folio 210 x 330 mm"),
            ("Ledger", "Ledger 431.8 x 279.4 mm"),
            ("Legal", "Legal 8.5 x 14 inches, 215.9 x 355.6 mm"),
            ("Letter", "Letter 8.5 x 11 inches, 215.9 x 279.4 mm"),
            ("Tabloid", "Tabloid 279.4 x 431.8 mm"),
            ("custom", "Custom")
        ],
        default = "A4"
    )]
    pub format: Option<String>,
    #[field(string = "Top Margin (mm)", default = 40.0)]
    pub margin_top: f64,
    #[field(string = "Bottom Margin (mm)", default = 20.0)]
    pub margin_bottom: f64,
    #[field(string = "Left Margin (mm)", default = 7.0)]
    pub margin_left: f64,
    #[field(string = "Right Margin (mm)", default = 7.0)]
    pub margin_right: f64,
    #[field(string = "Page height (mm)", default = 0)]
    pub page_height: i64,
    #[field(string = "Page width (mm)", default = 0)]
    pub page_width: i64,
    #[field(
        string = "Orientation",
        selection = [("Landscape", "Landscape"), ("Portrait", "Portrait")],
        default = "Landscape"
    )]
    pub orientation: Option<String>,
    #[field(string = "Display a header line", default = false)]
    pub header_line: bool,
    #[field(string = "Header spacing", default = 35)]
    pub header_spacing: i64,
    #[field(string = "Disable smart shrinking")]
    pub disable_shrinking: bool,
    #[field(string = "Output DPI", required, default = 90)]
    pub dpi: i64,
    #[field(
        string = "Print page width (mm)",
        compute = PaperPrintWidth,
        depends = ["format", "page_width", "page_height", "orientation"]
    )]
    pub print_page_width: f64,
    #[field(
        string = "Print page height (mm)",
        compute = PaperPrintHeight,
        depends = ["format", "page_width", "page_height", "orientation"]
    )]
    pub print_page_height: f64,
    #[field(string = "Use css margins", default = false)]
    pub css_margins: bool,
    #[field(
        string = "Associated reports",
        help = "Explicitly associated reports",
        inverse = "paperformat_id"
    )]
    pub report_ids: One2many<ReportAction>,
}

#[methods]
impl PaperFormat {
    pub const FORMAT_OR_PAGE: CodeTerm = CodeTerm::new(
        "base",
        "You can select either a format or a specific page width/height, but not both.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 1] = [Self::FORMAT_OR_PAGE];

    /// Odoo's `_check_format_or_page`: a standard format or a page size, not both.
    #[constraint(fields = ["format", "page_width", "page_height"])]
    fn check_format_or_page(records: &[FieldValues]) -> Result<(), CrisolError> {
        let both = records.iter().any(|record| {
            let format = record
                .get("format")
                .and_then(Value::as_text)
                .unwrap_or_default();
            let sized = ["page_width", "page_height"].iter().any(|field| {
                record
                    .get(field)
                    .and_then(Value::as_integer)
                    .unwrap_or_default()
                    != 0
            });
            format != PaperSize::CUSTOM && sized
        });
        match both {
            true => Err(CrisolError::Validation(
                Self::FORMAT_OR_PAGE.source.to_owned(),
            )),
            false => Ok(()),
        }
    }
}
