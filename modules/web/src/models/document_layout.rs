use crisol_core::typed::{Binary, Html, Image, Many2one};
use crisol_core::{Domain, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, PaperFormat, View};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::ReportLayout;
use crate::services::DocumentLayoutPreview;

/// `base.document.layout`: Configure Document Layout (General Settings ▸
/// Companies). Its fields are the company's, written to it when saved; the
/// preview shows a sample document with the values being chosen.
#[model(
    name = "base.document.layout",
    description = "Company Document Layout",
    transient
)]
pub struct DocumentLayout {
    pub id: i64,
    #[field(string = "Company", required, default = company(), on_delete = "cascade")]
    pub company_id: Many2one<Company>,
    #[field(string = "Logo", related = "company_id.logo")]
    pub logo: Option<Image>,
    #[field(string = "Tagline", related = "company_id.report_header")]
    pub report_header: Option<Html>,
    #[field(string = "Footer", related = "company_id.report_footer")]
    pub report_footer: Option<Html>,
    #[field(string = "Address", related = "company_id.company_details")]
    pub company_details: Option<Html>,
    #[field(string = "Paper format", related = "company_id.paperformat_id")]
    pub paperformat_id: Many2one<PaperFormat>,
    #[field(
        string = "Document Template",
        related = "company_id.external_report_layout_id"
    )]
    pub external_report_layout_id: Many2one<View>,
    #[field(
        string = "Text",
        related = "company_id.font",
        selection = [
            ("Lato", "Lato"),
            ("Roboto", "Roboto"),
            ("Open_Sans", "Open Sans"),
            ("Montserrat", "Montserrat"),
            ("Oswald", "Oswald"),
            ("Raleway", "Raleway"),
            ("Tajawal", "Tajawal"),
            ("Fira_Mono", "Fira Mono")
        ]
    )]
    pub font: Option<String>,
    #[field(string = "Primary Color", related = "company_id.primary_color")]
    pub primary_color: Option<String>,
    #[field(string = "Secondary Color", related = "company_id.secondary_color")]
    pub secondary_color: Option<String>,
    #[field(
        string = "Background",
        related = "company_id.layout_background",
        selection = [("Blank", "Blank"), ("Demo logo", "Demo logo"), ("Custom", "Custom")]
    )]
    pub layout_background: Option<String>,
    #[field(
        string = "Background Image",
        related = "company_id.layout_background_image"
    )]
    pub layout_background_image: Option<Binary>,
    #[field(
        string = "Layout",
        help = "Design of the printed documents",
        compute = "compute_report_layout_id",
        store,
        readonly = false,
        depends = ["external_report_layout_id"]
    )]
    pub report_layout_id: Many2one<ReportLayout>,
    #[field(
        string = "Preview",
        text,
        compute = "compute_preview",
        depends = [
            "company_id",
            "logo",
            "report_header",
            "report_footer",
            "company_details",
            "external_report_layout_id",
            "font",
            "primary_color",
            "secondary_color",
            "layout_background",
            "layout_background_image",
            "report_layout_id"
        ]
    )]
    pub preview: Option<String>,
}

#[methods]
impl DocumentLayout {
    pub const ONCHANGE_FIELDS: [&'static str; 1] = ["report_layout_id"];
    pub const ONCHANGE_METHOD: &'static str = "onchange_report_layout_id";
    pub const LAYOUT_MODEL: &'static str = "report.layout";

    /// The sample document of each wizard, with the values being chosen (Odoo's `_compute_preview`).
    #[api(private)]
    async fn compute_preview(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut previews = Vec::new();
        for record in ComputeArguments::records(&arguments) {
            previews.push(Json::from(
                DocumentLayoutPreview::render(environment, record).await?,
            ));
        }
        Ok(Json::Array(previews))
    }

    /// The layout of the company's document template; Light without one.
    #[api(private)]
    async fn compute_report_layout_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let layouts = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::LAYOUT_MODEL,
                        &Domain::all(),
                        &["view_id"],
                        &SearchOptions::new().order("sequence, id"),
                    )
                    .await
            })
            .await;
        let layouts = layouts?;
        let id_of = |layout: &FieldValues| layout.get("id").and_then(Value::as_integer);
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|record| {
                    let view_id = record["external_report_layout_id"].as_i64();
                    layouts
                        .iter()
                        .find(|layout| layout.get("view_id").and_then(Value::as_integer) == view_id)
                        .or_else(|| layouts.first())
                        .and_then(id_of)
                        .map_or(Json::Bool(false), Json::from)
                })
                .collect(),
        ))
    }

    /// Choosing a layout picks its template (Odoo's `_onchange_report_layout_id`).
    #[api(private)]
    async fn onchange_report_layout_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let values = ComputeArguments::values(&arguments);
        let Some(layout_id) = values.get("report_layout_id").and_then(Json::as_i64) else {
            return Ok(json!({}));
        };
        let layouts = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::LAYOUT_MODEL, vec![layout_id])
                    .read(environment, &["view_id"])
                    .await
            })
            .await;
        let view_id = layouts?
            .first()
            .and_then(|layout| layout.get("view_id").and_then(Value::as_integer));
        Ok(json!({ "external_report_layout_id": view_id }))
    }

    /// Continue: the values are the company's already; closes the dialog.
    #[api(write)]
    async fn document_layout_save(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(json!({"type": "ir.actions.act_window_close"}))
    }
}
