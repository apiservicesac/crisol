use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{AccessExplanationWizard, Grant};

/// `crisol.access.explain.line`: how one permission of the model weighs in
/// an explanation; the lines that decide come first.
#[model(
    name = "crisol.access.explain.line",
    description = "Access Explanation Line",
    order = "sequence, id",
    transient
)]
pub struct AccessExplanationLine {
    pub id: i64,
    #[field(
        string = "Explanation",
        help = "The explanation the line belongs to",
        required,
        index,
        on_delete = "cascade"
    )]
    pub explain_id: Many2one<AccessExplanationWizard>,
    #[field(string = "Sequence", help = "Deciding lines first", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Decides",
        help = "This permission makes the decision",
        default = false
    )]
    pub decides: bool,
    #[field(string = "Permission", help = "The permission weighed")]
    pub grant_id: Many2one<Grant>,
    #[field(
        string = "Effect",
        help = "Allow grants access; Restrict keeps only the records in scope; Deny forbids the records in scope",
        selection = [("allow", "Allow"), ("restrict", "Restrict"), ("deny", "Deny")]
    )]
    pub effect: Option<String>,
    #[field(
        string = "Applies to the User",
        help = "The permission is the user's, one of their groups' or everyone's",
        default = false
    )]
    pub applies: bool,
    #[field(
        string = "Gives the Operation",
        help = "The permission names the operation",
        default = false
    )]
    pub covers: bool,
    #[field(
        string = "Covers the Record",
        help = "The record is in the permission's scope and domain",
        selection = [("yes", "Yes"), ("no", "No")]
    )]
    pub matches: Option<String>,
}
