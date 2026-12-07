use crisol_core::{CrisolError, Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

/// What printing needs of an `ir.actions.report`, found by its external
/// identifier or by its `report_name` (Odoo's `_get_report`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportDefinition {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub report_type: String,
    pub report_name: String,
    pub paperformat_id: Option<i64>,
    pub print_report_name: Option<String>,
    pub attachment: Option<String>,
    pub attachment_use: bool,
    pub group_ids: Vec<i64>,
}

impl ReportDefinition {
    pub const MODEL: &'static str = "ir.actions.report";
    pub const FIELDS: [&'static str; 9] = [
        "name",
        "model",
        "report_type",
        "report_name",
        "paperformat_id",
        "print_report_name",
        "attachment",
        "attachment_use",
        "group_ids",
    ];
    /// Report types printed by a PDF engine: `qweb-pdf`, `qweb-pdf-<engine>`.
    pub const PDF_TYPE: &'static str = "qweb-pdf";

    pub async fn load(environment: &mut Environment, reference: &str) -> Result<Self, OrmError> {
        let rows = environment
            .as_superuser(async |environment| Self::search(environment, reference).await)
            .await;
        let row = rows?.into_iter().next().ok_or_else(|| {
            CrisolError::Validation(format!("The report {reference} does not exist."))
        })?;
        let text = |field: &str| row.get(field).and_then(Value::as_text).map(str::to_owned);
        Ok(Self {
            id: row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default(),
            name: text("name").unwrap_or_default(),
            model: text("model").unwrap_or_default(),
            report_type: text("report_type").unwrap_or_default(),
            report_name: text("report_name").unwrap_or_default(),
            paperformat_id: row.get("paperformat_id").and_then(Value::as_integer),
            print_report_name: text("print_report_name").filter(|name| !name.trim().is_empty()),
            attachment: text("attachment").filter(|name| !name.trim().is_empty()),
            attachment_use: row.get("attachment_use") == Some(&Value::Boolean(true)),
            group_ids: match row.get("group_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            },
        })
    }

    /// Whether the report prints as PDF.
    pub fn is_pdf(&self) -> bool {
        self.report_type.starts_with(Self::PDF_TYPE)
    }

    /// The engine a `qweb-pdf-<engine>` report asks for.
    pub fn engine(&self) -> Option<&str> {
        self.report_type
            .strip_prefix(Self::PDF_TYPE)
            .and_then(|rest| rest.strip_prefix('-'))
    }

    async fn search(
        environment: &mut Environment,
        reference: &str,
    ) -> Result<Vec<FieldValues>, OrmError> {
        if let Some((module, name)) = reference.split_once('.') {
            let domain = Domain::condition("module", DomainOperator::Equal, json!(module))
                .and(Domain::condition(
                    "name",
                    DomainOperator::Equal,
                    json!(name),
                ))
                .and(Domain::condition(
                    "model",
                    DomainOperator::Equal,
                    json!(Self::MODEL),
                ));
            let identifiers = environment
                .search_read(
                    "ir.model.data",
                    &domain,
                    &["res_id"],
                    &SearchOptions::new().limit(1),
                )
                .await?;
            if let Some(id) = identifiers
                .first()
                .and_then(|identifier| identifier.get("res_id").and_then(Value::as_integer))
            {
                return environment
                    .browse(Self::MODEL, vec![id])
                    .read(environment, &Self::FIELDS)
                    .await;
            }
        }
        let domain = Domain::condition("report_name", DomainOperator::Equal, json!(reference));
        environment
            .search_read(
                Self::MODEL,
                &domain,
                &Self::FIELDS,
                &SearchOptions::new().limit(1),
            )
            .await
    }
}
