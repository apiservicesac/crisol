use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{
    ChatterData, FollowerSubscriptions, MessagePoster, PostedMessage, ThreadCounters,
};

/// `mail.thread`: the chatter of a record. Models take it with
/// `inherit = "mail.thread"`: their records get messages, notes, followers
/// and tracked changes (`ThreadObserver`), and these methods.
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
    /// Posts a message or a note on the record (Odoo's `message_post`):
    /// `{"body", "message_type", "subtype_xmlid", "partner_ids",
    /// "attachment_ids", "subject"}`; answers the message id. The user needs
    /// write access to the record, as Odoo's `_mail_post_access`.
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

    /// Adds followers, or changes their subtypes (Odoo's `message_subscribe`):
    /// `{"partner_ids": [..], "subtype_ids": [..]}`. Anyone who may read the
    /// record follows it themselves; adding others needs write access.
    #[api(read)]
    async fn message_subscribe(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        FollowerSubscriptions::subscribe_from_request(environment, &records, &arguments).await?;
        Ok(Json::Bool(true))
    }

    /// Removes followers (`{"partner_ids": [..]}`), with the same rights as
    /// `message_subscribe`.
    #[api(read)]
    async fn message_unsubscribe(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        FollowerSubscriptions::unsubscribe_from_request(environment, &records, &arguments).await?;
        Ok(Json::Bool(true))
    }

    /// Everything the chatter shows of one record: messages with their
    /// tracked changes and attachments, followers, activities and what the
    /// user may do (Odoo's `/mail/thread/data` and `/mail/thread/messages`).
    #[api(read)]
    async fn mail_thread_data(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ChatterData::of(environment, &records, &arguments).await
    }

    /// The subtypes a follower may choose on this record, with the ones it
    /// follows (`{"follower_id": ..}`), Odoo's `/mail/read_subscription_data`.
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
