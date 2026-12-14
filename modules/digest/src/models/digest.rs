use chrono::NaiveDate;
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, User};
use crisol_module_base::services::ActionResponse;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::{DigestSender, DigestSubscriptions};

#[model(name = "digest.digest", description = "Digest", order = "name, id")]
pub struct Digest {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(
        string = "Recipients",
        relation = "digest_digest_res_users_rel",
        column = "digest_id",
        comodel_column = "user_id"
    )]
    pub user_ids: Many2many<User>,
    #[field(
        string = "Periodicity",
        selection = [("daily", "Daily"), ("weekly", "Weekly"), ("monthly", "Monthly"), ("quarterly", "Quarterly")],
        default = "daily",
        required
    )]
    pub periodicity: String,
    #[field(string = "Next Mailing Date", default = today())]
    pub next_run_date: Option<NaiveDate>,
    #[field(string = "Company", default = company())]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Status",
        selection = [("activated", "Activated"), ("deactivated", "Deactivated")],
        default = "activated",
        readonly
    )]
    pub state: String,
    #[field(string = "Is user subscribed", compute = "compute_is_subscribed", depends = ["user_ids"])]
    pub is_subscribed: bool,
    #[field(string = "Connected Users")]
    pub kpi_res_users_connected: bool,
    #[field(string = "Messages Sent")]
    pub kpi_mail_message_total: bool,
}

#[methods]
impl Digest {
    #[api(private)]
    async fn compute_is_subscribed(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let user = environment.context().user_id();
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|row| {
                    let subscribed = row
                        .get("user_ids")
                        .and_then(Json::as_array)
                        .is_some_and(|ids| ids.iter().any(|id| id.as_i64() == user));
                    json!(subscribed)
                })
                .collect(),
        ))
    }

    #[api(write, description = "Adds the signed-in user to the recipients")]
    async fn action_subscribe(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        DigestSubscriptions::subscribe(environment, &records).await?;
        Ok(ActionResponse::Reload.into())
    }

    #[api(write, description = "Removes the signed-in user from the recipients")]
    async fn action_unsubscribe(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        DigestSubscriptions::unsubscribe(environment, &records).await?;
        Ok(ActionResponse::Reload.into())
    }

    #[api(write, description = "Sends the digest to its recipients now")]
    async fn action_send(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        records.read(environment, &["id"]).await?;
        for digest in records.ids().to_vec() {
            DigestSender::send(environment, digest).await?;
        }
        Ok(ActionResponse::Reload.into())
    }

    #[api(write, description = "Starts or stops sending the digest")]
    async fn action_toggle_state(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        DigestSubscriptions::toggle(environment, &records).await?;
        Ok(ActionResponse::Reload.into())
    }
}
