use crisol_core::typed::Many2one;
use crisol_jobs::Cron;
use crisol_loader::ReflectedModel;
use crisol_macros::extend;

use crate::models::User;

#[extend(model = Cron::NAME, owner = "user_id")]
pub struct CronUser {
    #[field(
        string = "Model",
        help = "Model the handler works on.",
        on_delete = "cascade"
    )]
    pub model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Scheduler User",
        required,
        default = user(),
        on_delete = "restrict"
    )]
    pub user_id: Many2one<User>,
}
