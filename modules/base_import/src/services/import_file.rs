use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use crisol_core::CodeTerm;

use super::ImportOptions;
use crate::BaseImportModule;

pub struct ImportFile;

impl ImportFile {
    pub const MAX_ROWS: usize = 50_000;
    pub const XLSX: &'static str = ".xlsx";
    pub const UNREADABLE: CodeTerm = CodeTerm::new(
        BaseImportModule::NAME,
        "The file could not be read: import a CSV file or an Excel (.xlsx) workbook.",
        file!(),
    );
    pub const TOO_LONG: CodeTerm = CodeTerm::new(
        BaseImportModule::NAME,
        "The file has more than 50000 rows: split it into smaller files.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::UNREADABLE, Self::TOO_LONG];

    pub fn rows(
        content: &[u8],
        file_name: &str,
        options: &ImportOptions,
    ) -> Result<Vec<Vec<String>>, CodeTerm> {
        let rows = if file_name.to_lowercase().ends_with(Self::XLSX) {
            Self::workbook(content)?
        } else {
            Self::csv(content, options)?
        };
        if rows.len() > Self::MAX_ROWS + 1 {
            return Err(Self::TOO_LONG);
        }
        Ok(rows
            .into_iter()
            .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
            .collect())
    }

    fn csv(content: &[u8], options: &ImportOptions) -> Result<Vec<Vec<String>>, CodeTerm> {
        let text =
            match std::str::from_utf8(content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content)) {
                Ok(text) => text.to_owned(),
                Err(_) => content.iter().map(|byte| char::from(*byte)).collect(),
            };
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(options.separator)
            .quote(options.quoting)
            .has_headers(false)
            .flexible(true)
            .from_reader(text.as_bytes());
        reader
            .records()
            .take(Self::MAX_ROWS + 2)
            .map(|record| {
                record
                    .map(|record| record.iter().map(str::to_owned).collect())
                    .map_err(|_| Self::UNREADABLE)
            })
            .collect()
    }

    fn workbook(content: &[u8]) -> Result<Vec<Vec<String>>, CodeTerm> {
        let mut workbook: Xlsx<_> =
            Xlsx::new(Cursor::new(content.to_vec())).map_err(|_| Self::UNREADABLE)?;
        let sheet = workbook
            .sheet_names()
            .first()
            .cloned()
            .ok_or(Self::UNREADABLE)?;
        let range = workbook
            .worksheet_range(&sheet)
            .map_err(|_| Self::UNREADABLE)?;
        Ok(range
            .rows()
            .take(Self::MAX_ROWS + 2)
            .map(|row| row.iter().map(Self::cell).collect())
            .collect())
    }

    fn cell(data: &Data) -> String {
        match data {
            Data::Empty => String::new(),
            Data::Float(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
                format!("{number:.0}")
            }
            Data::DateTime(moment) => moment
                .as_datetime()
                .map(|moment| {
                    if moment.time() == chrono::NaiveTime::MIN {
                        moment.date().to_string()
                    } else {
                        moment.format("%Y-%m-%d %H:%M:%S").to_string()
                    }
                })
                .unwrap_or_default(),
            other => other.to_string(),
        }
    }
}
