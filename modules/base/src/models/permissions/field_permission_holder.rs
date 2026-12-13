use crisol_core::typed::Many2one;
use crisol_loader::ReflectedField;
use crisol_macros::extend;
use crisol_security::FieldPermission;

use crate::models::{Group, User};

#[extend(model = FieldPermission::NAME, owner = "user_id")]
pub struct FieldPermissionHolder {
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
}
