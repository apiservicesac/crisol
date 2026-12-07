use crisol_core::{CrisolError, Domain, DomainOperator, FieldValues, Value};
use std::sync::Arc;

use crisol_orm::{AttachmentStore, Environment, OrmError, SearchOptions};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue, ValueDisplay};
use serde_json::json;

use crate::services::{QwebRendering, ReportDefinition};

/// The PDFs a report keeps as attachments of their records (`attachment`,
/// an expression naming the file) and reloads instead of printing again
/// (`attachment_use`), as Odoo does for posted invoices.
pub struct ReportAttachments;

impl ReportAttachments {
    pub const ATTACHMENT_MODEL: &'static str = "ir.attachment";
    pub const PDF_MIMETYPE: &'static str = "application/pdf";

    /// The attachment's name for a record, when the report keeps them.
    pub async fn name(
        environment: &mut Environment,
        report: &ReportDefinition,
        record_id: i64,
    ) -> Result<Option<String>, OrmError> {
        let Some(expression) = &report.attachment else {
            return Ok(None);
        };
        let scope = QwebScope::new().with(
            "object",
            QwebValue::Records(QwebRecords::new(&report.model, vec![record_id])),
        );
        let value = QwebRendering::evaluate(environment, expression, scope).await?;
        Ok(value
            .is_truthy()
            .then(|| ValueDisplay::text(&value))
            .filter(|name| !name.trim().is_empty()))
    }

    /// The content of the record's attachment of that name.
    pub async fn find(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        name: &str,
    ) -> Result<Option<Vec<u8>>, OrmError> {
        let domain = Domain::condition("res_model", DomainOperator::Equal, json!(model))
            .and(Domain::condition(
                "res_id",
                DomainOperator::Equal,
                json!(record_id),
            ))
            .and(Domain::condition(
                "name",
                DomainOperator::Equal,
                json!(name),
            ));
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::ATTACHMENT_MODEL,
                        &domain,
                        &["checksum"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
        let Some(checksum) = rows?
            .first()
            .and_then(|row| row.get("checksum").and_then(Value::as_text))
            .map(str::to_owned)
        else {
            return Ok(None);
        };
        let store = Self::store(environment)?;
        Ok(Some(store.load(&checksum).await?))
    }

    pub async fn save(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        name: &str,
        content: &[u8],
    ) -> Result<(), OrmError> {
        let store = Self::store(environment)?;
        let checksum = store.store(content).await?;
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        Self::ATTACHMENT_MODEL,
                        vec![
                            FieldValues::new()
                                .with("name", name)
                                .with("res_model", model)
                                .with("res_id", record_id)
                                .with("checksum", checksum)
                                .with("file_size", content.len() as i64)
                                .with("mimetype", Self::PDF_MIMETYPE),
                        ],
                    )
                    .await
            })
            .await;
        created.map(|_| ())
    }

    fn store(environment: &Environment) -> Result<Arc<dyn AttachmentStore>, OrmError> {
        environment.attachment_store().cloned().ok_or_else(|| {
            CrisolError::Validation("No attachment store is configured.".to_owned()).into()
        })
    }
}
