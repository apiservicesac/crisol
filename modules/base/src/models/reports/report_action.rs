use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::jobs::ReportBatch;
use crate::models::{Group, PaperFormat, ReflectedModel};
use crate::services::ReportRenderer;

/// `ir.actions.report`: prints records of a model with a QWeb template
/// (`report_name`), as HTML or as PDF. Bound to a model
/// (`binding_model_id`), it shows in the Print menu of its forms and lists.
#[model(
    name = "ir.actions.report",
    description = "Report Action",
    order = "name, id"
)]
pub struct ReportAction {
    pub id: i64,
    #[field(string = "Action Name", required, translate)]
    pub name: String,
    #[field(string = "Model Name", required)]
    pub model: String,
    #[field(
        string = "Format",
        help = "The type of the report that will be rendered, each one having its own \
                rendering method. HTML means the report will be opened directly in your \
                browser, PDF means the report will be generated and downloaded by the user.",
        selection = [
            ("qweb-html", "HTML"),
            ("qweb-pdf", "PDF"),
            ("qweb-pdf-paper-muncher", "PDF (Paper Muncher)")
        ],
        default = "qweb-pdf",
        required
    )]
    pub report_type: String,
    #[field(
        string = "Technical Name",
        help = "External identifier of the QWeb template",
        required
    )]
    pub report_name: String,
    #[field(
        string = "Groups",
        help = "Only these groups see the report; everyone when empty",
        relation = "res_groups_report_rel",
        column = "uid",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
    #[field(
        string = "On Multiple Doc.",
        help = "If set to true, the action will not be displayed on the right toolbar of a form view."
    )]
    pub multi: bool,
    #[field(string = "Paper Format", index, on_delete = "set_null")]
    pub paperformat_id: Many2one<PaperFormat>,
    #[field(
        string = "Printed Report Name",
        help = "This is the filename of the report going to download. Keep empty to not change \
                the report filename. You can use a python expression with the 'object' and \
                'time' variables.",
        translate
    )]
    pub print_report_name: Option<String>,
    #[field(
        string = "Reload from Attachment",
        help = "If enabled, then the second time the user prints with same attachment name, \
                it returns the previous report."
    )]
    pub attachment_use: bool,
    #[field(
        string = "Save as Attachment Prefix",
        help = "This is the filename of the attachment used to store the printing result. Keep \
                empty to not save the printed reports. You can use a python expression with \
                the object and time variables."
    )]
    pub attachment: Option<String>,
    #[field(
        string = "Domain",
        help = "If set, the action will only appear on records that matches the domain.",
        text
    )]
    pub domain: Option<String>,
    #[field(
        string = "Binding Model",
        help = "Setting a value makes this action available in the Print menu of the given model.",
        index,
        on_delete = "cascade"
    )]
    pub binding_model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Binding Type",
        selection = [("action", "Action"), ("report", "Report")],
        default = "report",
        required
    )]
    pub binding_type: String,
}

#[methods]
impl ReportAction {
    /// Prints records (`{"report", "converter": "pdf" | "html", "ids"}`):
    /// answers the file as `{"content" (base64), "mimetype", "filename"}`,
    /// or `{"job_id"}` when so many records print as PDF that a job prints
    /// them (`ReportBatch`). The server's report download calls it.
    #[api(private)]
    async fn render_report(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let report = arguments["report"].as_str().unwrap_or_default();
        let converter = arguments["converter"].as_str().unwrap_or_default();
        let ids: Vec<i64> = arguments["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_i64)
            .collect();
        if ReportBatch::is_batch(converter, &ids) {
            let job_id = ReportBatch::queue(environment, report, converter, &ids).await?;
            return Ok(json!({"job_id": job_id}));
        }
        let output = ReportRenderer::render(environment, report, &ids, converter).await?;
        Ok(json!({
            "content": STANDARD.encode(&output.content),
            "mimetype": output.mimetype,
            "filename": output.filename,
        }))
    }
}
