use crisol_hooks::{BusChannel, BusProtocol};
use crisol_orm::sql::{ColumnValues, SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::models::Bus;

pub struct BusNotifier;

impl BusNotifier {
    pub async fn send(
        environment: &mut Environment,
        channel: &BusChannel,
        kind: &str,
        payload: Json,
    ) -> Result<(), OrmError> {
        Self::send_many(environment, &[(channel.clone(), kind.to_owned(), payload)]).await
    }

    pub async fn send_many(
        environment: &mut Environment,
        notifications: &[(BusChannel, String, Json)],
    ) -> Result<(), OrmError> {
        if notifications.is_empty() || environment.registry().model(Bus::NAME).is_err() {
            return Ok(());
        }
        let mut parameters = SqlParameters::new();
        let channels = parameters.push_array(ColumnValues::Text(
            notifications
                .iter()
                .map(|(channel, _, _)| Some(channel.to_string()))
                .collect(),
        ));
        let messages = parameters.push_array(ColumnValues::Text(
            notifications
                .iter()
                .map(|(_, kind, payload)| {
                    Some(json!({ "type": kind, "payload": payload }).to_string())
                })
                .collect(),
        ));
        let user = parameters.push_integer(environment.context().user_id().unwrap_or_default());
        let notify = parameters.push_text(BusProtocol::NOTIFY_CHANNEL);
        let sql = format!(
            "WITH inserted AS (\
                 INSERT INTO bus_bus (channel, message, create_uid, create_date, write_uid, write_date) \
                 SELECT channel, message, NULLIF({user}, 0), now(), NULLIF({user}, 0), now() \
                 FROM unnest({channels}, {messages}) AS sent(channel, message) RETURNING id) \
             SELECT pg_notify({notify}, (SELECT MAX(id) FROM inserted)::text)"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}
