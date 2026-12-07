use crisol_macros::{extend, methods};
use crisol_module_base::models::WindowAction;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::SmsComposer;
use crate::services::SmsComposition;

/// The SMS button of phone fields: the composer for the record, sending to
/// the number of the field (Odoo's `sms_button` widget).
#[extend(model = "mail.thread")]
pub struct ThreadSms {}

#[methods]
impl ThreadSms {
    /// `{"number_field_name"}` → the Send SMS dialog for the record.
    #[api(read)]
    async fn action_send_sms(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let number_field_name = arguments
            .get("number_field_name")
            .and_then(Json::as_str)
            .unwrap_or("phone");
        Ok(json!({
            "type": WindowAction::NAME,
            "name": environment.translate(&SmsComposition::DIALOG_TITLE),
            "res_model": SmsComposer::NAME,
            "target": "new",
            "views": [[false, "form"]],
            "context": {
                "default_composition_mode": "comment",
                "default_res_model": records.model(),
                "default_res_id": records.ids().first().copied().unwrap_or_default(),
                "default_number_field_name": number_field_name,
                "dialog_size": "medium",
            },
        }))
    }
}
