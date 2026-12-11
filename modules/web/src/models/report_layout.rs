use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::View;

#[model(
    name = "report.layout",
    description = "Report Layout",
    order = "sequence"
)]
pub struct ReportLayout {
    pub id: i64,
    #[field(string = "Document Template", required, on_delete = "cascade")]
    pub view_id: Many2one<View>,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(string = "Sequence", default = 50)]
    pub sequence: i64,
}
