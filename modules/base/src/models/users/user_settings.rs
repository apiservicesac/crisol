use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::User;

/// `res.users.settings`: the settings of one user that the user changes
/// for themselves, like Odoo's. Modules add their own fields (the web
/// client's color scheme); `UserSettingsCreator` gives every user theirs.
#[model(
    name = "res.users.settings",
    description = "User Settings",
    unique = "user_id",
    owner = "user_id"
)]
pub struct UserSettings {
    pub id: i64,
    #[field(string = "User", required, on_delete = "cascade")]
    pub user_id: Many2one<User>,
}
