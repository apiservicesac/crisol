use crisol_core::typed::{Binary, Html, Image, Many2one};
use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_loader::View;
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, DocumentBackground, DocumentFont, PaperFormat};
use crisol_module_base::services::ActionResponse;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::ReportLayout;
use crate::services::{DocumentLayoutPreview, LogoColors};

#[model(
    name = "base.document.layout",
    description = "Company Document Layout",
    company = "company_id",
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
    #[field(string = "Text", related = "company_id.font", selection)]
    pub font: Option<DocumentFont>,
    #[field(string = "Primary Color", related = "company_id.primary_color")]
    pub primary_color: Option<String>,
    #[field(string = "Secondary Color", related = "company_id.secondary_color")]
    pub secondary_color: Option<String>,
    #[field(
        string = "Background",
        related = "company_id.layout_background",
        selection
    )]
    pub layout_background: Option<DocumentBackground>,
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
        string = "Logo Primary Color",
        compute = "compute_logo_primary_color",
        depends = ["logo", "company_id"]
    )]
    pub logo_primary_color: Option<String>,
    #[field(
        string = "Logo Secondary Color",
        compute = "compute_logo_secondary_color",
        depends = ["logo", "company_id"]
    )]
    pub logo_secondary_color: Option<String>,
    #[field(
        string = "Custom Colors",
        help = "The colors differ from those of the logo",
        compute = "compute_custom_colors",
        depends = ["logo_primary_color", "logo_secondary_color", "primary_color", "secondary_color"]
    )]
    pub custom_colors: bool,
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
    pub const LOGO_ONCHANGE_FIELDS: [&'static str; 1] = ["logo"];
    pub const LOGO_ONCHANGE_METHOD: &'static str = "onchange_logo";

    #[api(private)]
    async fn compute_logo_primary_color(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::logo_colors(environment, &arguments, |colors| colors.primary).await
    }

    #[api(private)]
    async fn compute_logo_secondary_color(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::logo_colors(environment, &arguments, |colors| colors.secondary).await
    }

    async fn logo_colors(
        environment: &mut Environment,
        arguments: &Json,
        pick: fn(LogoColors) -> String,
    ) -> Result<Json, OrmError> {
        let mut colors = Vec::new();
        for record in ComputeArguments::records(arguments) {
            colors.push(
                LogoColors::of_record(environment, record)
                    .await?
                    .map_or(Json::Bool(false), |logo| Json::from(pick(logo))),
            );
        }
        Ok(Json::Array(colors))
    }

    #[api(private)]
    async fn compute_custom_colors(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records);
        let same = |record: &Json, color: &str, logo: &str| {
            let logo = record.get(logo).and_then(Json::as_str);
            logo.is_none()
                || record
                    .get(color)
                    .and_then(Json::as_str)
                    .map(str::to_lowercase)
                    == logo.map(str::to_lowercase)
        };
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|record| {
                    Json::Bool(
                        !(same(record, "primary_color", "logo_primary_color")
                            && same(record, "secondary_color", "logo_secondary_color")),
                    )
                })
                .collect(),
        ))
    }

    #[api(private)]
    async fn onchange_logo(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let values = ComputeArguments::values(&arguments);
        let Some(logo) = values
            .get("logo")
            .and_then(Json::as_str)
            .filter(|logo| !logo.is_empty())
        else {
            return Ok(json!({}));
        };
        let record = json!({ "logo": logo });
        Ok(match LogoColors::of_record(environment, &record).await? {
            Some(colors) => {
                json!({ "primary_color": colors.primary, "secondary_color": colors.secondary })
            }
            None => json!({}),
        })
    }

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
                        ReportLayout::NAME,
                        &Domain::all(),
                        &["view_id"],
                        &SearchOptions::new().order(Order::by("sequence").then_by("id")),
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
                    .browse(ReportLayout::NAME, vec![layout_id])
                    .read(environment, &["view_id"])
                    .await
            })
            .await;
        let view_id = layouts?
            .first()
            .and_then(|layout| layout.get("view_id").and_then(Value::as_integer));
        Ok(json!({ "external_report_layout_id": view_id }))
    }

    #[api(write)]
    async fn document_layout_save(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(ActionResponse::CloseWindow.into())
    }
}
