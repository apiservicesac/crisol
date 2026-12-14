use crisol_core::Value;
use crisol_core::typed::Many2many;
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::PortalAccounts;

#[model(name = "portal.wizard", description = "Grant Portal Access", transient)]
pub struct PortalWizard {
    pub id: i64,
    #[field(
        string = "Partners",
        relation = "portal_wizard_res_partner_rel",
        column = "wizard_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
}

#[methods]
impl PortalWizard {
    #[api(
        write,
        description = "Give the contacts a portal user and send them an invitation"
    )]
    async fn action_grant_access(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let partners = Self::partners(environment, &records).await?;
        PortalAccounts::grant(environment, &partners).await
    }

    #[api(write, description = "Archive the portal users of the contacts")]
    async fn action_revoke_access(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let partners = Self::partners(environment, &records).await?;
        PortalAccounts::revoke(environment, &partners).await
    }

    #[api(
        write,
        description = "Send the invitation again to the contacts' portal users"
    )]
    async fn action_invite_again(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let partners = Self::partners(environment, &records).await?;
        PortalAccounts::invite_again(environment, &partners).await
    }
}

impl PortalWizard {
    async fn partners(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<Vec<i64>, OrmError> {
        let mut partners = Vec::new();
        for wizard in records.read(environment, &["partner_ids"]).await? {
            if let Some(Value::Ids(ids)) = wizard.get("partner_ids") {
                partners.extend(ids.iter().copied());
            }
        }
        partners.sort_unstable();
        partners.dedup();
        Ok(partners)
    }
}
