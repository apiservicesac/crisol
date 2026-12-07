use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::Cron;

/// `ir.cron.trigger`: runs a scheduled action at a moment besides its next
/// call (Odoo's `_trigger`): as soon as possible when the moment has passed.
/// The worker deletes the triggers it serves.
#[model(
    name = "ir.cron.trigger",
    unaudited,
    description = "Triggered actions",
    order = "call_at, id",
    rec_name = "cron_id"
)]
pub struct CronTrigger {
    pub id: i64,
    #[field(string = "Cron", required, index, on_delete = "cascade")]
    pub cron_id: Many2one<Cron>,
    #[field(string = "Call At", required, index)]
    pub call_at: DateTime<Utc>,
}
