use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::View;

/// `report.layout`: a design of printed documents (Light, Boxed, Bold,
/// Striped) and the QWeb template that draws it.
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
