use crisol_core::typed::Many2one;
use crisol_jobs::Job;
use crisol_macros::extend;

use crate::models::User;

#[extend(model = Job::NAME, owner = "user_id")]
pub struct JobUser {
    #[field(
        string = "User",
        help = "The job runs as this user, with their access rights; without one, as the superuser.",
        on_delete = "set_null"
    )]
    pub user_id: Many2one<User>,
}
