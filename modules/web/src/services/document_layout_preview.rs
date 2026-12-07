use crisol_core::{FieldValues, Value};
use crisol_module_base::services::QwebRendering;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use serde_json::Value as Json;

/// The sample document of the Document Layout wizard with the values being
/// chosen: they are written to the company inside a savepoint, the sample
/// is rendered as it will print, and the savepoint is rolled back, so the
/// templates read the company as usual. Images show once saved.
pub struct DocumentLayoutPreview;

impl DocumentLayoutPreview {
    pub const TEMPLATE: &'static str = "web.report_invoice_wizard_preview";
    pub const COMPANY_MODEL: &'static str = "res.company";
    pub const SAVEPOINT: &'static str = "document_layout_preview";
    /// The wizard's fields the preview takes from the form.
    pub const PREVIEWED_FIELDS: [&'static str; 8] = [
        "report_header",
        "report_footer",
        "company_details",
        "external_report_layout_id",
        "font",
        "primary_color",
        "secondary_color",
        "layout_background",
    ];

    pub async fn render(environment: &mut Environment, record: &Json) -> Result<String, OrmError> {
        let Some(company_id) = record.get("company_id").and_then(Json::as_i64) else {
            return Ok(String::new());
        };
        let registry = environment.registry().clone();
        let schema = registry.model(Self::COMPANY_MODEL)?;
        let mut values = FieldValues::new();
        for field_name in Self::PREVIEWED_FIELDS {
            if let Some(json) = record.get(field_name) {
                values.insert(
                    field_name,
                    Value::from_json(&schema.field(field_name)?.kind, json)?,
                );
            }
        }
        Self::savepoint(environment, "SAVEPOINT").await?;
        let rendered = Self::render_with(environment, company_id, values).await;
        Self::savepoint(environment, "ROLLBACK TO SAVEPOINT").await?;
        Self::savepoint(environment, "RELEASE SAVEPOINT").await?;
        rendered
    }

    async fn render_with(
        environment: &mut Environment,
        company_id: i64,
        values: FieldValues,
    ) -> Result<String, OrmError> {
        let written = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::COMPANY_MODEL, vec![company_id])
                    .write(environment, values)
                    .await
            })
            .await;
        written?;
        let company = QwebRecords::new(Self::COMPANY_MODEL, vec![company_id]);
        let scope = QwebScope::new()
            .with("company", QwebValue::Records(company))
            .with("report_type", QwebValue::from("html"));
        QwebRendering::render(environment, Self::TEMPLATE, scope, &[]).await
    }

    async fn savepoint(environment: &mut Environment, command: &str) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(format!(
                "{command} {}",
                SqlIdentifier::quote(Self::SAVEPOINT)?
            )))
            .await?;
        Ok(())
    }
}
