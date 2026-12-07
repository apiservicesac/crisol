use crisol_core::typed::Many2one;
use crisol_macros::extend;

use crate::models::User;

/// The user a queued job (`crisol.job`, declared by crisol-jobs) runs as.
#[extend(model = "crisol.job")]
pub struct JobUser {
    #[field(
        string = "User",
        help = "The job runs as this user, with their access rights; without one, as the superuser.",
        on_delete = "set_null"
    )]
    pub user_id: Many2one<User>,
}
