use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{Group, ReflectedField, User};

/// `crisol.field.access`: hides a field or makes it read-only for a group, a
/// user or everyone. A user's own entries win over their groups' entries,
/// which win over entries for everyone; at the same level the most
/// permissive wins.
#[model(
    name = "crisol.field.access",
    description = "Field access",
    order = "model, field, id"
)]
pub struct FieldPermission {
    pub id: i64,
    #[field(string = "Active", help = "Only active entries count", default = true)]
    pub active: bool,
    #[field(
        string = "Model",
        help = "Technical name of the model",
        required,
        index
    )]
    pub model: String,
    #[field(string = "Field Name", help = "Technical name of the field", required)]
    pub field: String,
    #[field(
        string = "Field",
        help = "The field, found from the model and field names",
        index,
        on_delete = "cascade"
    )]
    pub field_id: Many2one<ReflectedField>,
    #[field(
        string = "Group",
        help = "Group the entry applies to",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(
        string = "User",
        help = "User the entry applies to; without group nor user it applies to everyone",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Access",
        help = "Hidden fields are left out of reads, views and exports; read-only fields refuse writes",
        selection = [("hidden", "Hidden"), ("readonly", "Read-only"), ("editable", "Editable")],
        required,
        default = "hidden"
    )]
    pub level: String,
}
