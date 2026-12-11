use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{
    ChatterData, FollowerSubscriptions, MessagePoster, PostedMessage, ThreadCounters,
};

#[model(name = "mail.thread", description = "Email Thread", abstract_model)]
pub struct MailThread {
    pub id: i64,
    #[field(string = "Is Follower", compute = "compute_message_is_follower", depends = ["id"])]
    pub message_is_follower: bool,
    #[field(
        string = "Attachment Count",
        compute = "compute_message_attachment_count",
        depends = ["id"]
    )]
    pub message_attachment_count: i64,
}

#[methods]
impl MailThread {
    #[api(write)]
    async fn message_post(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let posted = PostedMessage::from_arguments(&arguments)?;
        let mut message_ids = Vec::with_capacity(records.len());
        for record_id in records.ids() {
            message_ids.push(
                MessagePoster::post(environment, records.model(), *record_id, &posted).await?,
            );
        }
        Ok(Json::from(message_ids.first().copied().unwrap_or_default()))
    }

    #[api(read)]
    async fn message_subscribe(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        FollowerSubscriptions::subscribe_from_request(environment, &records, &arguments).await?;
        Ok(Json::Bool(true))
    }

    #[api(read)]
    async fn message_unsubscribe(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        FollowerSubscriptions::unsubscribe_from_request(environment, &records, &arguments).await?;
        Ok(Json::Bool(true))
    }

    #[api(read)]
    async fn mail_thread_data(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ChatterData::of(environment, &records, &arguments).await
    }

    #[api(read)]
    async fn mail_follower_subtypes(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        FollowerSubscriptions::subtype_choices(environment, &records, &arguments).await
    }

    #[api(private)]
    async fn compute_message_is_follower(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ThreadCounters::is_follower(environment, records.model(), &arguments).await
    }

    #[api(private)]
    async fn compute_message_attachment_count(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ThreadCounters::attachment_count(environment, records.model(), &arguments).await
    }
}
