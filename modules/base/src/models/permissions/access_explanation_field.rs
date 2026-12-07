use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{AccessExplanationWizard, ReflectedField};

/// `crisol.access.explain.field`: a field of the model the user may not see
/// or change, in an explanation.
#[model(
    name = "crisol.access.explain.field",
    description = "Access Explanation Field",
    order = "id",
    transient
)]
pub struct AccessExplanationField {
    pub id: i64,
    #[field(
        string = "Explanation",
        help = "The explanation the line belongs to",
        required,
        index,
        on_delete = "cascade"
    )]
    pub explain_id: Many2one<AccessExplanationWizard>,
    #[field(string = "Field", help = "The restricted field")]
    pub field_id: Many2one<ReflectedField>,
    #[field(
        string = "Access",
        help = "Hidden fields are left out of reads, views and exports; read-only fields refuse writes",
        selection = [("hidden", "Hidden"), ("readonly", "Read-only"), ("editable", "Editable")]
    )]
    pub level: Option<String>,
}
