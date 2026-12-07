use crisol_core::typed::Many2one;
use crisol_macros::extend;

use crate::models::{ReflectedModel, User};

/// The model and the user of a scheduled action (`ir.cron`, declared by
/// crisol-jobs): the user its jobs run as.
#[extend(model = "ir.cron")]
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
