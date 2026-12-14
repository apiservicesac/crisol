use crisol_core::Value;
use crisol_core::typed::Many2many;
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::PortalShares;

#[model(name = "portal.share", description = "Portal Sharing", transient)]
pub struct PortalShare {
    pub id: i64,
    #[field(string = "Related Document Model", required)]
    pub res_model: String,
    #[field(string = "Related Document ID", required)]
    pub res_id: i64,
    #[field(
        string = "Recipients",
        relation = "portal_share_res_partner_rel",
        column = "share_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
    #[field(string = "Note", help = "Add extra content to display in the email")]
    pub note: Option<String>,
}

#[methods]
impl PortalShare {
    #[api(write, description = "Email the recipients a link to the document")]
    async fn action_send_mail(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let mut answer = Json::Null;
        for share in records
            .read(environment, &["res_model", "res_id", "partner_ids", "note"])
            .await?
        {
            let model = share
                .get("res_model")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            let id = share
                .get("res_id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let partners = match share.get("partner_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            };
            let note = share
                .get("note")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            answer = PortalShares::send(environment, &model, id, &partners, &note).await?;
        }
        Ok(answer)
    }
}
