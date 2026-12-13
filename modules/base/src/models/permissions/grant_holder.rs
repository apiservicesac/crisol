use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_security::Grant;

use crate::models::{Group, User};

#[extend(model = Grant::NAME, owner = "user_id")]
pub struct GrantHolder {
    #[field(
        string = "Group",
        help = "Group the permission applies to",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(
        string = "User",
        help = "User the permission applies to; without group nor user it applies to everyone",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
}
