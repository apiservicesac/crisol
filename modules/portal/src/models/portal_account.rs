use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::PortalDetails;

#[model(name = "portal.account", description = "Portal Account", transient)]
pub struct PortalAccount {
    pub id: i64,
}

#[methods]
impl PortalAccount {
    #[api(
        read,
        description = "The signed-in user's contact details and the countries to pick from"
    )]
    async fn get_details(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        PortalDetails::read(environment).await
    }

    #[api(write, description = "Saves the signed-in user's contact details")]
    async fn save_details(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        PortalDetails::write(environment, &arguments).await
    }
}
