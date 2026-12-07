use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

use crate::models::{Group, ModuleCategory};

/// `res.groups.privilege`: one line of the user form, whose options are its
/// groups from the lowest to the highest (Sales: User / Administrator).
#[model(
    name = "res.groups.privilege",
    description = "Privilege",
    order = "sequence, name"
)]
pub struct GroupPrivilege {
    pub id: i64,
    #[field(string = "Name", help = "Shown in the user form", required, translate)]
    pub name: String,
    #[field(
        string = "Description",
        help = "What the privilege gives",
        text,
        translate
    )]
    pub description: Option<String>,
    #[field(
        string = "Placeholder",
        help = "Text of the empty option in the user form",
        translate
    )]
    pub placeholder: Option<String>,
    #[field(
        string = "Sequence",
        help = "Order inside the application",
        default = 100
    )]
    pub sequence: i64,
    #[field(
        string = "Category",
        help = "Application the privilege belongs to",
        index
    )]
    pub category_id: Many2one<ModuleCategory>,
    #[field(
        string = "Groups",
        help = "Options of the privilege, lowest first",
        inverse = "privilege_id"
    )]
    pub group_ids: One2many<Group>,
}
