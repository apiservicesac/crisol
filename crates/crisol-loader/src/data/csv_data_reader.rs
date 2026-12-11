use crisol_views::{DataField, DataRecord, DataValue};

use crate::LoaderError;

/// Reads an Odoo-style CSV data file: the model comes from the file name
/// (`security/ir.model.access.csv`), the `id` column is the external
/// identifier and `field:id` columns are references.
pub(crate) struct CsvDataReader;

impl CsvDataReader {
    pub(crate) const IDENTIFIER_COLUMN: &'static str = "id";
    pub(crate) const REFERENCE_SUFFIX: &'static str = ":id";

    pub(crate) fn is_csv(path: &str) -> bool {
        path.ends_with(".csv")
    }

    pub(crate) fn read(path: &str, content: &str) -> Result<Vec<DataRecord>, LoaderError> {
        let invalid = |reason: String| LoaderError::File {
            path: path.to_owned(),
            reason,
        };
        let file_name = path.rsplit('/').next().unwrap_or(path);
        let model = file_name.trim_end_matches(".csv").to_owned();
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(content.as_bytes());
        let headers = reader
            .headers()
            .map_err(|error| invalid(error.to_string()))?
            .clone();
        let identifier_position = headers
            .iter()
            .position(|header| header == Self::IDENTIFIER_COLUMN)
            .ok_or_else(|| invalid("missing `id` column".to_owned()))?;
        let mut records = Vec::new();
        for row in reader.records() {
            let row = row.map_err(|error| invalid(error.to_string()))?;
            let mut fields = Vec::with_capacity(headers.len());
            for (position, (header, cell)) in headers.iter().zip(row.iter()).enumerate() {
                if position == identifier_position {
                    continue;
                }
                let field = match header.strip_suffix(Self::REFERENCE_SUFFIX) {
                    Some(_) if cell.is_empty() => continue,
                    Some(name) => DataField {
                        name: name.to_owned(),
                        value: DataValue::Reference(cell.to_owned()),
                        language: None,
                    },
                    None => DataField {
                        name: header.to_owned(),
                        value: DataValue::Text(cell.to_owned()),
                        language: None,
                    },
                };
                fields.push(field);
            }
            records.push(DataRecord {
                xml_id: row.get(identifier_position).unwrap_or_default().to_owned(),
                model: model.clone(),
                fields,
                noupdate: false,
            });
        }
        Ok(records)
    }
}
