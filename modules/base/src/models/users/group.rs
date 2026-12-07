use crisol_core::typed::{Many2many, Many2one, One2many};
use crisol_macros::model;

use crate::models::{FieldPermission, Grant, GroupPrivilege, User};

/// `res.groups`: access groups. A group implies others (Odoo's `implied_ids`)
/// and may be one option of a privilege of the user form.
#[model(
    name = "res.groups",
    description = "Access Groups",
    order = "privilege_id, sequence, name"
)]
pub struct Group {
    pub id: i64,
    #[field(help = "Name of the group", required, translate)]
    pub name: String,
    #[field(
        string = "Privilege",
        help = "Line of the user form this group is an option of",
        index
    )]
    pub privilege_id: Many2one<GroupPrivilege>,
    #[field(
        string = "Sequence",
        help = "Order among the options of the privilege",
        default = 10
    )]
    pub sequence: i64,
    #[field(string = "Comment", help = "What the group is for", text, translate)]
    pub comment: Option<String>,
    #[field(
        string = "Share Group",
        help = "Group of external users (portal, public)",
        default = false
    )]
    pub share: bool,
    #[field(
        string = "Implied groups",
        help = "Members also get these groups",
        relation = "res_groups_implied_rel",
        column = "gid",
        comodel_column = "hid"
    )]
    pub implied_ids: Many2many<Group>,
    #[field(
        string = "Users",
        help = "Direct members",
        relation = "res_groups_users_rel",
        column = "gid",
        comodel_column = "uid"
    )]
    pub user_ids: Many2many<User>,
    #[field(
        string = "API Keys maximum duration days",
        help = "Determines the maximum duration of an api key created by a user belonging to this group.",
        default = 0.0
    )]
    pub api_key_duration: f64,
    #[field(
        string = "Permissions",
        help = "What the members of the group may do on each model",
        inverse = "group_id"
    )]
    pub grant_ids: One2many<Grant>,
    #[field(
        string = "Field Access",
        help = "Fields hidden from or read-only for the members of the group",
        inverse = "group_id"
    )]
    pub field_access_ids: One2many<FieldPermission>,
}
