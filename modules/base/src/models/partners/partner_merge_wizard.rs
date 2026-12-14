use crisol_core::Value;
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::models::Partner;
use crate::services::{ActionResponse, PartnerMerge};

#[model(
    name = "base.partner.merge.automatic.wizard",
    description = "Merge Partner Wizard",
    transient
)]
pub struct PartnerMergeWizard {
    pub id: i64,
    #[field(
        string = "Contacts",
        relation = "base_partner_merge_automatic_wizard_res_partner_rel",
        column = "wizard_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
    #[field(
        string = "Destination Contact",
        help = "The contact the others are merged into",
        on_delete = "cascade"
    )]
    pub dst_partner_id: Option<Many2one<Partner>>,
}

#[methods]
impl PartnerMergeWizard {
    #[api(write, description = "Merge the contacts into the destination contact")]
    async fn action_merge(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        for wizard in records
            .read(environment, &["partner_ids", "dst_partner_id"])
            .await?
        {
            let partners = match wizard.get("partner_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            };
            let destination = wizard
                .get("dst_partner_id")
                .and_then(Value::as_integer)
                .or_else(|| partners.first().copied())
                .unwrap_or_default();
            PartnerMerge::merge(environment, destination, &partners).await?;
        }
        records.unlink(environment).await?;
        Ok(ActionResponse::Reload.into())
    }

    #[api(read, description = "How many records point at each contact")]
    async fn partner_reference_counts(
        environment: &mut Environment,
        _records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let ids: Vec<i64> = arguments
            .get("partner_ids")
            .and_then(Json::as_array)
            .map(|ids| ids.iter().filter_map(Json::as_i64).collect())
            .unwrap_or_default();
        let counts = environment
            .as_superuser(async |environment| {
                PartnerMerge::reference_counts(environment, &ids).await
            })
            .await?;
        Ok(json!(
            counts
                .into_iter()
                .map(|(id, count)| (id.to_string(), json!(count)))
                .collect::<serde_json::Map<String, Json>>()
        ))
    }
}
