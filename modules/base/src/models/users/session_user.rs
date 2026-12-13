use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_security::Session;

use crate::models::User;

#[extend(model = Session::NAME, owner = "user_id")]
pub struct SessionUser {
    #[field(
        string = "User",
        help = "Owner of the session",
        required,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
}
