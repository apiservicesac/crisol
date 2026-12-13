use std::fmt::Write;

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordSet};
use crisol_qweb::{HtmlEscaper, QwebRecords, QwebValue, ValueDisplay};

use crate::models::Partner;
use crate::services::{PartnerAddress, QwebFieldFormatter};

pub struct QwebContactFormatter;

impl QwebContactFormatter {
    pub const CONTACT_FIELDS: [&'static str; 4] = ["name", "address", "phone", "email"];
    pub const COMMERCIAL_NAME: &'static str = "commercial_company_name";
    pub const ADDRESS: &'static str = "address";

    pub async fn format(
        environment: &mut Environment,
        partners: &QwebRecords,
        options: &QwebValue,
    ) -> Result<String, OrmError> {
        let wanted = Self::wanted_fields(options);
        let schema = environment.registry().model(&partners.model)?.clone();
        let mut readable: Vec<&str> = wanted
            .iter()
            .map(String::as_str)
            .filter(|field| *field != Self::ADDRESS && schema.field(field).is_ok())
            .collect();
        if schema.field(Self::COMMERCIAL_NAME).is_ok() {
            readable.push(Self::COMMERCIAL_NAME);
        }
        let records = RecordSet::new(&partners.model, partners.ids.to_vec());
        let rows = records.read(environment, &readable).await?;
        let addresses = match partners.model.as_ref() == Partner::NAME {
            true => PartnerAddress::display(environment, &records).await?,
            false => serde_json::Value::Null,
        };
        let vat_label = schema
            .field(Partner::FIELD_VAT)
            .map(|field| field.string.clone())
            .unwrap_or_default();
        let mut html = String::new();
        for row in rows {
            let id = row
                .get(ModelSchema::ID)
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let address = addresses[id.to_string()].as_str();
            html.push_str("<address class=\"o_contact\">");
            for field in &wanted {
                let line = Self::line(field, &row, address, &vat_label);
                if let Some(line) = line.filter(|line| !line.is_empty()) {
                    let _ = write!(html, "<div class=\"o_contact_{field}\">{line}</div>");
                }
            }
            html.push_str("</address>");
        }
        Ok(html)
    }

    fn wanted_fields(options: &QwebValue) -> Vec<String> {
        match options.get("fields") {
            Some(QwebValue::List(fields)) => fields.iter().map(ValueDisplay::text).collect(),
            _ => Self::CONTACT_FIELDS
                .iter()
                .map(|field| (*field).to_owned())
                .collect(),
        }
    }

    fn line(
        field: &str,
        row: &FieldValues,
        address: Option<&str>,
        vat_label: &str,
    ) -> Option<String> {
        match field {
            Self::ADDRESS => address.map(|address| {
                QwebFieldFormatter::text(&Self::without_company(
                    address.trim(),
                    row.get(Self::COMMERCIAL_NAME).and_then(Value::as_text),
                ))
            }),
            Partner::FIELD_VAT => row.get(field).and_then(Value::as_text).map(|vat| {
                format!(
                    "{}: {}",
                    HtmlEscaper::escape(vat_label),
                    HtmlEscaper::escape(vat)
                )
            }),
            other => row
                .get(other)
                .and_then(Value::as_text)
                .map(HtmlEscaper::escape),
        }
    }

    fn without_company(address: &str, company: Option<&str>) -> String {
        match (address.split_once('\n'), company) {
            (Some((first, rest)), Some(company)) if first.trim() == company => rest.to_owned(),
            _ => address.to_owned(),
        }
    }
}
