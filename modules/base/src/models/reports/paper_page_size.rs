use crisol_core::{FieldValues, Value};

use crate::models::PaperSize;

/// The printed page of a paper format: the standard size (or the custom
/// one), swapped in landscape.
pub struct PaperPageSize;

impl PaperPageSize {
    pub const LANDSCAPE: &'static str = "Landscape";

    /// `(width, height)` in millimetres of a paper format's values.
    pub fn of(record: &FieldValues) -> (f64, f64) {
        let format = record
            .get("format")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let dimension = |field: &str| {
            record
                .get(field)
                .and_then(Value::as_integer)
                .map_or(0.0, |millimetres| millimetres as f64)
        };
        let (width, height) = match PaperSize::of(format) {
            Some(size) => (size.width, size.height),
            None if format == PaperSize::CUSTOM => {
                (dimension("page_width"), dimension("page_height"))
            }
            None => (0.0, 0.0),
        };
        match record.get("orientation").and_then(Value::as_text) == Some(Self::LANDSCAPE) {
            true => (height, width),
            false => (width, height),
        }
    }
}
