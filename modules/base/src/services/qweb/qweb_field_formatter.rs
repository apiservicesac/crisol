use chrono::{DateTime, NaiveDateTime, Utc};
use crisol_core::{FieldDefinition, FieldKind, ServerDateFormat, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_qweb::{HtmlEscaper, QwebRecords, QwebValue, ValueArithmetic, ValueDisplay};
use rust_decimal::Decimal;
use sqlx::Row;

use crate::services::{CurrencyFormat, LanguageFormats, PartnerAddress};

/// Formats values as Odoo's `ir.qweb.field.*` converters do for `t-field`
/// and for `t-out` with a `widget`: numbers, amounts, dates and times in
/// the user's language and timezone, selections by label, relations by
/// name, text with line breaks, images as `<img>`, contacts as addresses.
pub struct QwebFieldFormatter;

impl QwebFieldFormatter {
    pub const DEFAULT_DIGITS: usize = 2;
    pub const COMPANY_MODEL: &'static str = "res.company";
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const CONTACT_FIELDS: [&'static str; 4] = ["name", "address", "phone", "email"];
    pub const COMMERCIAL_NAME: &'static str = "commercial_company_name";

    /// `t-field` of a record's field; `None` when the field is empty.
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
                    Self::record_currency(environment, records).await?,
                );
            }
            return Self::widget(environment, formats, value, &options).await;
        }
        let html = match (&field.kind, value) {
            (FieldKind::Monetary, value) => {
                let currency = match options.get("display_currency") {
                    Some(currency) => currency.clone(),
                    None => Self::record_currency(environment, records).await?,
                };
                Self::monetary(environment, formats, value, &currency).await?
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
            (FieldKind::Image { .. } | FieldKind::Binary, value) => Self::image(value, options),
            (_, value) => ValueDisplay::html(value),
        };
        Ok(Some(html))
    }

    /// `t-out` with `widget` (and the widget of a `t-field`).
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
                Self::monetary(environment, formats, value, &currency).await?
            }
            ("float", value) => Self::float(formats, value, options),
            ("integer", value) => {
                formats.integer(ValueArithmetic::to_float(value).unwrap_or_default() as i64)
            }
            ("date", QwebValue::Date(date)) => formats.date(*date),
            ("date", QwebValue::DateTime(moment)) => {
                let local = Self::local_time(environment, *moment).await?;
                formats.date(local.date())
            }
            ("datetime", QwebValue::DateTime(moment)) => {
                Self::datetime(environment, formats, *moment, options).await?
            }
            ("text", value) => Self::text(&ValueDisplay::text(value)),
            ("image", value) => Self::image(value, options),
            ("contact", QwebValue::Records(partners)) => {
                Self::contact(environment, partners, options).await?
            }
            ("many2one", QwebValue::Records(linked)) => Self::names(environment, linked).await?,
            (_, value) => ValueDisplay::html(value),
        };
        Ok(Some(html))
    }

    /// Odoo's `format_amount`: the amount rounded and written with the
    /// currency's symbol; without a currency, the company's.
    pub async fn monetary(
        environment: &mut Environment,
        formats: &LanguageFormats,
        amount: &QwebValue,
        currency: &QwebValue,
    ) -> Result<String, OrmError> {
        let amount = ValueArithmetic::to_decimal(amount).unwrap_or(Decimal::ZERO);
        let currency_id = match currency {
            QwebValue::Records(currency) if !currency.is_empty() => Some(currency.ids[0]),
            _ => Self::company_currency(environment).await?,
        };
        Ok(match currency_id {
            Some(currency_id) => HtmlEscaper::escape(
                &CurrencyFormat::load(environment, currency_id)
                    .await?
                    .format(amount, formats),
            ),
            None => formats.decimal(amount, Self::DEFAULT_DIGITS as u32),
        })
    }

    /// A UTC moment in the user's timezone, written in their language.
    pub async fn datetime(
        environment: &mut Environment,
        formats: &LanguageFormats,
        moment: DateTime<Utc>,
        options: &QwebValue,
    ) -> Result<String, OrmError> {
        let local = Self::local_time(environment, moment).await?;
        Ok(match options.get("widget").and_then(QwebValue::as_text) {
            Some("date") => formats.date(local.date()),
            _ => formats.datetime(local),
        })
    }

    /// The moment in the environment's timezone (UTC without one), from
    /// PostgreSQL's timezone database.
    pub async fn local_time(
        environment: &mut Environment,
        moment: DateTime<Utc>,
    ) -> Result<NaiveDateTime, OrmError> {
        let Some(timezone) = environment.timezone().map(str::to_owned) else {
            return Ok(moment.naive_utc());
        };
        let mut parameters = SqlParameters::new();
        let moment_placeholder = parameters.push_text(&moment.to_rfc3339());
        let zone_placeholder = parameters.push_text(&timezone);
        let sql = format!(
            "SELECT to_char({moment_placeholder}::timestamptz AT TIME ZONE {zone_placeholder}, 'YYYY-MM-DD HH24:MI:SS') \
             WHERE EXISTS (SELECT 1 FROM pg_timezone_names WHERE name = {zone_placeholder})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let local = rows
            .first()
            .map(|row| row.try_get::<String, _>(0))
            .transpose()?
            .and_then(|text| NaiveDateTime::parse_from_str(&text, ServerDateFormat::DATETIME).ok());
        Ok(local.unwrap_or_else(|| moment.naive_utc()))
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

    /// Text with its line breaks kept.
    fn text(text: &str) -> String {
        HtmlEscaper::escape(text).replace('\n', "<br/>")
    }

    fn image(value: &QwebValue, options: &QwebValue) -> String {
        let content = ValueDisplay::text(value);
        let mime = Self::image_mime(&content);
        let alt = options
            .get("alt")
            .map(ValueDisplay::text)
            .unwrap_or_default();
        let style = options
            .get("style")
            .map(|style| {
                format!(
                    " style=\"{}\"",
                    HtmlEscaper::escape(&ValueDisplay::text(style))
                )
            })
            .unwrap_or_default();
        format!(
            "<img src=\"data:{mime};base64,{content}\" alt=\"{}\"{style}/>",
            HtmlEscaper::escape(&alt)
        )
    }

    /// The image type of base64 content, from its first bytes.
    pub fn image_mime(base64_content: &str) -> &'static str {
        match base64_content.get(..4) {
            Some("iVBO") => "image/png",
            Some("/9j/") => "image/jpeg",
            Some("R0lG") => "image/gif",
            Some("UklG") => "image/webp",
            Some("PD94" | "PHN2") => "image/svg+xml",
            _ => "image/png",
        }
    }

    /// The display names of linked records, comma separated.
    async fn names(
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

    /// Odoo's `contact` widget: the partner's name, postal address and the
    /// `fields` asked for (`name`, `address`, `phone`, `mobile`, `email`,
    /// `website`, `vat`), one line each.
    async fn contact(
        environment: &mut Environment,
        partners: &QwebRecords,
        options: &QwebValue,
    ) -> Result<String, OrmError> {
        let wanted: Vec<String> = match options.get("fields") {
            Some(QwebValue::List(fields)) => fields.iter().map(ValueDisplay::text).collect(),
            _ => Self::CONTACT_FIELDS
                .iter()
                .map(|field| (*field).to_owned())
                .collect(),
        };
        let schema = environment.registry().model(&partners.model)?.clone();
        let mut readable: Vec<&str> = wanted
            .iter()
            .map(String::as_str)
            .filter(|field| *field != "address" && schema.field(field).is_ok())
            .collect();
        if schema.field(Self::COMMERCIAL_NAME).is_ok() {
            readable.push(Self::COMMERCIAL_NAME);
        }
        let records = RecordSet::new(&partners.model, partners.ids.to_vec());
        let rows = records.read(environment, &readable).await?;
        let addresses = match partners.model.as_ref() == Self::PARTNER_MODEL {
            true => PartnerAddress::display(environment, &records).await?,
            false => serde_json::Value::Null,
        };
        let mut html = String::new();
        for row in rows {
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            html.push_str("<address class=\"o_contact\">");
            for field in &wanted {
                let line = match field.as_str() {
                    "address" => addresses[id.to_string()].as_str().map(|address| {
                        Self::text(&Self::without_company(
                            address.trim(),
                            row.get(Self::COMMERCIAL_NAME).and_then(Value::as_text),
                        ))
                    }),
                    "vat" => row.get("vat").and_then(Value::as_text).map(|vat| {
                        format!(
                            "{}: {}",
                            HtmlEscaper::escape(
                                &schema
                                    .field("vat")
                                    .map(|field| field.string.clone())
                                    .unwrap_or_default()
                            ),
                            HtmlEscaper::escape(vat)
                        )
                    }),
                    other => row
                        .get(other)
                        .and_then(Value::as_text)
                        .map(HtmlEscaper::escape),
                };
                if let Some(line) = line.filter(|line| !line.is_empty()) {
                    html.push_str(&format!("<div class=\"o_contact_{field}\">{line}</div>"));
                }
            }
            html.push_str("</address>");
        }
        Ok(html)
    }

    /// The address without its first line when that line is the company's
    /// name (Odoo's `without_company`): the name has its own line.
    fn without_company(address: &str, company: Option<&str>) -> String {
        match (address.split_once('\n'), company) {
            (Some((first, rest)), Some(company)) if first.trim() == company => rest.to_owned(),
            _ => address.to_owned(),
        }
    }

    /// The currency of a record: its `currency_id`, else its company's.
    async fn record_currency(
        environment: &mut Environment,
        records: &QwebRecords,
    ) -> Result<QwebValue, OrmError> {
        let schema = environment.registry().model(&records.model)?.clone();
        for field in ["currency_id", "company_id"] {
            if schema.field(field).is_err() {
                continue;
            }
            let rows = environment
                .browse(&records.model, records.ids.to_vec())
                .read(environment, &[field])
                .await?;
            let Some(linked) = rows
                .first()
                .and_then(|row| row.get(field).and_then(Value::as_integer))
            else {
                continue;
            };
            let currency_id = match field {
                "currency_id" => Some(linked),
                _ => Self::currency_of_company(environment, linked).await?,
            };
            if let Some(currency_id) = currency_id {
                return Ok(QwebValue::Records(QwebRecords::new(
                    CurrencyFormat::CURRENCY_MODEL,
                    vec![currency_id],
                )));
            }
        }
        Ok(QwebValue::Boolean(false))
    }

    async fn company_currency(environment: &mut Environment) -> Result<Option<i64>, OrmError> {
        match environment.company_id() {
            Some(company_id) => Self::currency_of_company(environment, company_id).await,
            None => Ok(None),
        }
    }

    async fn currency_of_company(
        environment: &mut Environment,
        company_id: i64,
    ) -> Result<Option<i64>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::COMPANY_MODEL, vec![company_id])
                    .read(environment, &["currency_id"])
                    .await
            })
            .await;
        Ok(rows?
            .first()
            .and_then(|row| row.get("currency_id").and_then(Value::as_integer)))
    }

    fn with_entry(options: &QwebValue, key: &str, value: QwebValue) -> QwebValue {
        let mut entries: Vec<(QwebValue, QwebValue)> = match options {
            QwebValue::Dict(entries) => entries.iter().cloned().collect(),
            _ => Vec::new(),
        };
        entries.push((QwebValue::from(key), value));
        QwebValue::dict(entries)
    }

    /// `False`, `None`, an empty string or an empty recordset.
    fn is_empty(value: &QwebValue) -> bool {
        match value {
            QwebValue::Records(records) => records.is_empty(),
            QwebValue::Text(text) => text.is_empty(),
            other => other.is_none_or_false(),
        }
    }
}
