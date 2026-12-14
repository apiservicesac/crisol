use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::PortalAccess;

#[model(name = "portal.mixin", description = "Portal Mixin", abstract_model)]
pub struct PortalMixin {
    pub id: i64,
    #[field(string = "Portal Access URL", help = "Customer Portal URL", compute = "compute_access_url", depends = ["id"])]
    pub access_url: Option<String>,
    #[field(string = "Security Token", copy = false)]
    pub access_token: Option<String>,
}

#[methods]
impl PortalMixin {
    #[api(private)]
    async fn compute_access_url(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = environment;
        let model = records.model().to_owned();
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|row| match row.get("id").and_then(Json::as_i64) {
                    Some(id) => json!(PortalAccess::path(&model, id)),
                    None => json!("#"),
                })
                .collect(),
        ))
    }

    #[api(
        write,
        description = "The link that opens the record's document without signing in"
    )]
    async fn get_share_url(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        records.read(environment, &["id"]).await?;
        let mut urls = Vec::new();
        for id in records.ids().to_vec() {
            urls.push(json!(
                PortalAccess::share_url(environment, records.model(), id).await?
            ));
        }
        Ok(Json::Array(urls))
    }
}
