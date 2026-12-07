/// A standard paper size of `report.paperformat.format`, in millimetres,
/// portrait.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaperSize {
    pub key: &'static str,
    pub width: f64,
    pub height: f64,
}

impl PaperSize {
    pub const CUSTOM: &'static str = "custom";
    pub const SIZES: [PaperSize; 30] = [
        Self::new("A0", 841.0, 1189.0),
        Self::new("A1", 594.0, 841.0),
        Self::new("A2", 420.0, 594.0),
        Self::new("A3", 297.0, 420.0),
        Self::new("A4", 210.0, 297.0),
        Self::new("A5", 148.0, 210.0),
        Self::new("A6", 105.0, 148.0),
        Self::new("A7", 74.0, 105.0),
        Self::new("A8", 52.0, 74.0),
        Self::new("A9", 37.0, 52.0),
        Self::new("B0", 1000.0, 1414.0),
        Self::new("B1", 707.0, 1000.0),
        Self::new("B2", 500.0, 707.0),
        Self::new("B3", 353.0, 500.0),
        Self::new("B4", 250.0, 353.0),
        Self::new("B5", 176.0, 250.0),
        Self::new("B6", 125.0, 176.0),
        Self::new("B7", 88.0, 125.0),
        Self::new("B8", 62.0, 88.0),
        Self::new("B9", 33.0, 62.0),
        Self::new("B10", 31.0, 44.0),
        Self::new("C5E", 163.0, 229.0),
        Self::new("Comm10E", 105.0, 241.0),
        Self::new("DLE", 110.0, 220.0),
        Self::new("Executive", 190.5, 254.0),
        Self::new("Folio", 210.0, 330.0),
        Self::new("Ledger", 431.8, 279.4),
        Self::new("Legal", 215.9, 355.6),
        Self::new("Letter", 215.9, 279.4),
        Self::new("Tabloid", 279.4, 431.8),
    ];

    const fn new(key: &'static str, width: f64, height: f64) -> Self {
        Self { key, width, height }
    }

    pub fn of(key: &str) -> Option<PaperSize> {
        Self::SIZES.iter().find(|size| size.key == key).copied()
    }
}
