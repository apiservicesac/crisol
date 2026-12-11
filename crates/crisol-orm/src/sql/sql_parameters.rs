use crisol_core::{FieldKind, Value};
use sqlx::postgres::PgArguments;

use super::{ColumnValues, SqlFragment};
use crate::OrmError;

/// Bound parameters of one statement; each push returns its `$n` placeholder.
#[derive(Debug, Default, Clone)]
pub struct SqlParameters {
    parameters: Vec<(ColumnValues, bool)>,
}

impl SqlParameters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_value(&mut self, kind: &FieldKind, value: &Value) -> Result<String, OrmError> {
        Ok(self.push(ColumnValues::single(kind, value)?, false))
    }

    pub fn push_array(&mut self, values: ColumnValues) -> String {
        self.push(values, true)
    }

    pub fn push_ids(&mut self, ids: &[i64]) -> String {
        self.push(ColumnValues::ids(ids), true)
    }

    pub fn push_text(&mut self, text: &str) -> String {
        self.push(ColumnValues::Text(vec![Some(text.to_owned())]), false)
    }

    pub fn len(&self) -> usize {
        self.parameters.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty()
    }

    /// Appends a fragment compiled with its own parameters: its `$n`
    /// placeholders are renumbered after the ones already pushed and its
    /// `SqlFragment::ALIAS` becomes `alias`. Returns the SQL to embed.
    pub fn append(&mut self, fragment: &SqlFragment, alias: &str) -> String {
        let offset = self.parameters.len();
        self.parameters
            .extend(fragment.parameters.parameters.iter().cloned());
        let sql = fragment.sql.replace(SqlFragment::ALIAS, alias);
        let mut renumbered = String::with_capacity(sql.len());
        let mut characters = sql.chars().peekable();
        while let Some(character) = characters.next() {
            renumbered.push(character);
            if character != '$' {
                continue;
            }
            let mut digits = String::new();
            while let Some(digit) = characters.next_if(char::is_ascii_digit) {
                digits.push(digit);
            }
            match digits.parse::<usize>() {
                Ok(position) => renumbered.push_str(&(position + offset).to_string()),
                Err(_) => renumbered.push_str(&digits),
            }
        }
        renumbered
    }

    pub(crate) fn into_arguments(self) -> Result<PgArguments, OrmError> {
        let mut arguments = PgArguments::default();
        for (values, is_array) in self.parameters {
            if is_array {
                values.bind_array(&mut arguments)?;
            } else {
                values.bind_scalar(&mut arguments)?;
            }
        }
        Ok(arguments)
    }

    fn push(&mut self, values: ColumnValues, is_array: bool) -> String {
        self.parameters.push((values, is_array));
        format!("${}", self.parameters.len())
    }
}
