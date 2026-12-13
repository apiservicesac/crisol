use chrono::{DateTime, Utc};
use crisol_core::{FieldDefinition, FieldKind};
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{HtmlEscaper, QwebRecords, QwebValue, ValueArithmetic, ValueDisplay};

use crate::services::{
    LanguageFormats, QwebContactFormatter, QwebImage, QwebLocalTime, QwebMonetary,
};

pub struct QwebFieldFormatter;

impl QwebFieldFormatter {
    pub const DEFAULT_DIGITS: usize = 2;

    pub async fn field(
        environment: &mut Environment,
        formats: &LanguageFormats,
        field: &FieldDefinition,
        records: &QwebRecords,
        value: &QwebValue,
        options: &QwebValue,
    ) -> Result<Option<String>, OrmError> {
        if Self::is_empty(value) && !matches!(field.kind, FieldKind::Boolean) {
            return Ok(None);
        }
        if let Some(widget) = options.get("widget").and_then(QwebValue::as_text) {
            let mut options = options.clone();
            if widget == "monetary" && options.get("display_currency").is_none() {
                options = Self::with_entry(
                    &options,
                    "display_currency",
                    QwebMonetary::record_currency(environment, records).await?,
                );
            }
            return Self::widget(environment, formats, value, &options).await;
        }
        let html = match (&field.kind, value) {
            (FieldKind::Monetary, value) => {
                let currency = match options.get("display_currency") {
                    Some(currency) => currency.clone(),
                    None => QwebMonetary::record_currency(environment, records).await?,
                };
                QwebMonetary::format(environment, formats, value, &currency).await?
            }
            (FieldKind::Float, value) => Self::float(formats, value, options),
            (FieldKind::Integer, QwebValue::Integer(number)) => formats.integer(*number),
            (FieldKind::Date, QwebValue::Date(date)) => formats.date(*date),
            (FieldKind::DateTime, QwebValue::DateTime(moment)) => {
                Self::datetime(environment, formats, *moment, options).await?
            }
            (FieldKind::Selection(choices), value) => {
                let key = ValueDisplay::text(value);
                let label = choices
                    .iter()
                    .find(|choice| choice.value == key)
                    .map_or(key.clone(), |choice| choice.label.clone());
                HtmlEscaper::escape(&label)
            }
            (
                FieldKind::Many2one { .. }
                | FieldKind::Many2many { .. }
                | FieldKind::One2many { .. },
                QwebValue::Records(linked),
            ) => Self::names(environment, linked).await?,
            (FieldKind::Text, value) => Self::text(&ValueDisplay::text(value)),
            (FieldKind::Image { .. } | FieldKind::Binary, value) => QwebImage::html(value, options),
            (_, value) => ValueDisplay::html(value),
        };
        Ok(Some(html))
    }

    pub async fn widget(
        environment: &mut Environment,
        formats: &LanguageFormats,
        value: &QwebValue,
        options: &QwebValue,
    ) -> Result<Option<String>, OrmError> {
        if Self::is_empty(value) {
            return Ok(None);
        }
        let widget = options
            .get("widget")
            .and_then(QwebValue::as_text)
            .unwrap_or_default();
        let html = match (widget, value) {
            ("monetary", value) => {
                let currency = options
                    .get("display_currency")
                    .cloned()
                    .unwrap_or(QwebValue::Boolean(false));
                QwebMonetary::format(environment, formats, value, &currency).await?
            }
            ("float", value) => Self::float(formats, value, options),
            ("integer", value) => {
                formats.integer(ValueArithmetic::to_float(value).unwrap_or_default() as i64)
            }
            ("date", QwebValue::Date(date)) => formats.date(*date),
            ("date", QwebValue::DateTime(moment)) => {
                let local = QwebLocalTime::convert(environment, *moment).await?;
                formats.date(local.date())
            }
            ("datetime", QwebValue::DateTime(moment)) => {
                Self::datetime(environment, formats, *moment, options).await?
            }
            ("text", value) => Self::text(&ValueDisplay::text(value)),
            ("image", value) => QwebImage::html(value, options),
            ("contact", QwebValue::Records(partners)) => {
                QwebContactFormatter::format(environment, partners, options).await?
            }
            ("many2one", QwebValue::Records(linked)) => Self::names(environment, linked).await?,
            (_, value) => ValueDisplay::html(value),
        };
        Ok(Some(html))
    }

    pub async fn datetime(
        environment: &mut Environment,
        formats: &LanguageFormats,
        moment: DateTime<Utc>,
        options: &QwebValue,
    ) -> Result<String, OrmError> {
        let local = QwebLocalTime::convert(environment, moment).await?;
        Ok(match options.get("widget").and_then(QwebValue::as_text) {
            Some("date") => formats.date(local.date()),
            _ => formats.datetime(local),
        })
    }

    fn float(formats: &LanguageFormats, value: &QwebValue, options: &QwebValue) -> String {
        let digits = options
            .get("precision")
            .and_then(QwebValue::as_integer)
            .and_then(|digits| usize::try_from(digits).ok())
            .unwrap_or(Self::DEFAULT_DIGITS);
        match value {
            QwebValue::Decimal(number) => formats.decimal(*number, digits as u32),
            other => formats.float(ValueArithmetic::to_float(other).unwrap_or_default(), digits),
        }
    }

    pub(crate) fn text(text: &str) -> String {
        HtmlEscaper::escape(text).replace('\n', "<br/>")
    }

    pub(crate) async fn names(
        environment: &mut Environment,
        linked: &QwebRecords,
    ) -> Result<String, OrmError> {
        let names = environment
            .display_names(&linked.model, &linked.ids)
            .await?;
        Ok(linked
            .ids
            .iter()
            .filter_map(|id| names.get(id))
            .map(|name| HtmlEscaper::escape(name))
            .collect::<Vec<_>>()
            .join(", "))
    }

    fn with_entry(options: &QwebValue, key: &str, value: QwebValue) -> QwebValue {
        let mut entries: Vec<(QwebValue, QwebValue)> = match options {
            QwebValue::Dict(entries) => entries.iter().cloned().collect(),
            _ => Vec::new(),
        };
        entries.push((QwebValue::from(key), value));
        QwebValue::dict(entries)
    }

    fn is_empty(value: &QwebValue) -> bool {
        match value {
            QwebValue::Records(records) => records.is_empty(),
            QwebValue::Text(text) => text.is_empty(),
            other => other.is_none_or_false(),
        }
    }
}
