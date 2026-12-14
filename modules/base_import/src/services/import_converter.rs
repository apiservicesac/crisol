use std::collections::HashMap;

use chrono::NaiveDate;
use crisol_core::{
    CodeTerm, Domain, ExternalIdentifier, FieldDefinition, FieldKind, UserMessage, Value,
};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::BaseImportModule;

pub struct ImportConverter {
    references: HashMap<(String, String), Result<i64, UserMessage>>,
}

impl ImportConverter {
    pub const NOT_NUMBER: CodeTerm =
        CodeTerm::new(BaseImportModule::NAME, "«%s» is not a number.", file!());
    pub const NOT_DATE: CodeTerm = CodeTerm::new(
        BaseImportModule::NAME,
        "«%s» is not a date; write it as 2026-12-31 or 31/12/2026.",
        file!(),
    );
    pub const NOT_BOOLEAN: CodeTerm =
        CodeTerm::new(BaseImportModule::NAME, "«%s» is not yes or no.", file!());
    pub const NOT_OPTION: CodeTerm = CodeTerm::new(
        BaseImportModule::NAME,
        "«%s» is not one of the options.",
        file!(),
    );
    pub const NO_RECORD: CodeTerm =
        CodeTerm::new(BaseImportModule::NAME, "No record is named «%s».", file!());
    pub const MANY_RECORDS: CodeTerm = CodeTerm::new(
        BaseImportModule::NAME,
        "Several records are named «%s»; use its external ID.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 6] = [
        Self::NOT_NUMBER,
        Self::NOT_DATE,
        Self::NOT_BOOLEAN,
        Self::NOT_OPTION,
        Self::NO_RECORD,
        Self::MANY_RECORDS,
    ];
    const TRUE: [&'static str; 6] = ["1", "true", "yes", "y", "x", "sí"];
    const FALSE: [&'static str; 4] = ["0", "false", "no", "n"];
    const DATE_FORMATS: [&'static str; 3] = ["%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y"];

    pub fn new() -> Self {
        Self {
            references: HashMap::new(),
        }
    }

    pub async fn value(
        &mut self,
        environment: &mut Environment,
        field: &FieldDefinition,
        cell: &str,
    ) -> Result<Option<Value>, OrmError> {
        let text = cell.trim();
        if text.is_empty() {
            return Ok(None);
        }
        let refused = |term: CodeTerm| -> Result<Option<Value>, OrmError> {
            Err(environment.user_error(UserMessage::new(term).argument(text)))
        };
        Ok(Some(match &field.kind {
            FieldKind::Char | FieldKind::Text | FieldKind::Html => Value::Text(text.to_owned()),
            FieldKind::Integer => match text.replace([' ', '\u{a0}'], "").parse::<i64>() {
                Ok(number) => Value::Integer(number),
                Err(_) => return refused(Self::NOT_NUMBER),
            },
            FieldKind::Float | FieldKind::Monetary => match Self::number(text) {
                Some(number) => Value::from_json(&field.kind, &json!(number))?,
                None => return refused(Self::NOT_NUMBER),
            },
            FieldKind::Boolean => {
                let lowered = text.to_lowercase();
                if Self::TRUE.contains(&lowered.as_str()) {
                    Value::Boolean(true)
                } else if Self::FALSE.contains(&lowered.as_str()) {
                    Value::Boolean(false)
                } else {
                    return refused(Self::NOT_BOOLEAN);
                }
            }
            FieldKind::Date => match Self::date(text) {
                Some(date) => Value::Date(date),
                None => return refused(Self::NOT_DATE),
            },
            FieldKind::DateTime => match Self::date(text.get(..10).unwrap_or(text)) {
                Some(date) => Value::from_json(
                    &field.kind,
                    &json!(format!("{} {}", date, text.get(11..).unwrap_or("00:00:00"))),
                )?,
                None => return refused(Self::NOT_DATE),
            },
            FieldKind::Selection(options) => {
                let lowered = text.to_lowercase();
                match options.iter().find(|option| {
                    option.value.to_lowercase() == lowered || option.label.to_lowercase() == lowered
                }) {
                    Some(option) => Value::Text(option.value.clone()),
                    None => return refused(Self::NOT_OPTION),
                }
            }
            FieldKind::Many2one { comodel, .. } => {
                Value::Integer(self.reference(environment, comodel, text).await?)
            }
            FieldKind::Many2many { comodel, .. } => {
                let mut ids = Vec::new();
                for name in text
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                {
                    ids.push(self.reference(environment, comodel, name).await?);
                }
                Value::Ids(ids)
            }
            _ => return Ok(None),
        }))
    }

    async fn reference(
        &mut self,
        environment: &mut Environment,
        comodel: &str,
        text: &str,
    ) -> Result<i64, OrmError> {
        let key = (comodel.to_owned(), text.to_owned());
        if let Some(found) = self.references.get(&key) {
            return found
                .clone()
                .map_err(|message| environment.user_error(message));
        }
        let found = Self::lookup(environment, comodel, text).await?;
        self.references.insert(key, found.clone());
        found.map_err(|message| environment.user_error(message))
    }

    async fn lookup(
        environment: &mut Environment,
        comodel: &str,
        text: &str,
    ) -> Result<Result<i64, UserMessage>, OrmError> {
        if let Ok(identifier) = ExternalIdentifier::parse(text)
            && let Ok(id) = environment.reference(&identifier).await
        {
            return Ok(Ok(id));
        }
        let registry = environment.registry().clone();
        let schema = registry.model(comodel)?;
        let name_field = schema
            .rec_name()
            .filter(|field| {
                schema
                    .field(field)
                    .is_ok_and(|definition| definition.computation.is_none())
            })
            .unwrap_or("name");
        let found = environment
            .search(
                comodel,
                &Domain::equal(name_field, json!(text)),
                &SearchOptions::new().limit(2),
            )
            .await?;
        Ok(match found.ids() {
            [id] => Ok(*id),
            [] => Err(UserMessage::new(Self::NO_RECORD).argument(text)),
            _ => Err(UserMessage::new(Self::MANY_RECORDS).argument(text)),
        })
    }

    fn number(text: &str) -> Option<f64> {
        let cleaned: String = text
            .chars()
            .filter(|character| !matches!(character, ' ' | '\u{a0}'))
            .collect();
        let normalized = match (cleaned.rfind(','), cleaned.rfind('.')) {
            (Some(comma), Some(dot)) if comma > dot => cleaned.replace('.', "").replace(',', "."),
            (Some(_), Some(_)) => cleaned.replace(',', ""),
            (Some(_), None) => cleaned.replace(',', "."),
            _ => cleaned,
        };
        normalized.parse().ok()
    }

    fn date(text: &str) -> Option<NaiveDate> {
        Self::DATE_FORMATS
            .iter()
            .find_map(|format| NaiveDate::parse_from_str(text, format).ok())
    }
}

impl Default for ImportConverter {
    fn default() -> Self {
        Self::new()
    }
}
