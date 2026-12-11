use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::User;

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
