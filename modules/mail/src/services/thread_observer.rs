use std::collections::{BTreeMap, BTreeSet, HashMap};

use crisol_core::{BoxFuture, CodeTerm, FieldKind, FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};
use serde_json::json;

use super::{
    CurrentPartner, DocumentNames, EmailLayout, FollowerSubscriptions, MessagePoster,
    PostedMessage, TrackingValues,
};

/// What `mail.thread` does when its records change (Odoo's overrides of
/// `create`, `write` and `unlink`): the creator follows a new record and a
/// "created" note is logged; changes of tracked fields are logged with
/// their values before and after; users set in tracked user fields follow
/// the record; deleting records deletes their messages, followers and
/// activities.
pub struct ThreadObserver;

impl ThreadObserver {
    pub const MIXIN: &'static str = "mail.thread";
    pub const USER_MODEL: &'static str = "res.users";
    pub const MESSAGE_MODEL: &'static str = "mail.message";
    pub const ACTIVITY_MODEL: &'static str = "mail.activity";
    pub const CREATED: CodeTerm = CodeTerm::new(
        "mail",
        "%s created",
        "modules/mail/src/services/thread_observer.rs",
    );

    /// Whether `mail`'s data is loaded: while it installs, records created
    /// by the data of the modules loaded before it are not logged.
    async fn ready(environment: &mut Environment) -> bool {
        XmlReferences::record_id(environment, PostedMessage::NOTE_SUBTYPE)
            .await
            .is_ok()
    }

    async fn on_created(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if !Self::ready(environment).await {
            return Ok(());
        }
        if let Some(partner_id) = CurrentPartner::of(environment).await? {
            FollowerSubscriptions::subscribe(environment, model, ids, &[partner_id], None).await?;
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let label = DocumentNames::model_label(environment, model).await?;
        let body = format!(
            "<p>{}</p>",
            EmailLayout::escape(&environment.translate(&Self::CREATED).replace("%s", &label))
        );
        let note = PostedMessage::note(&body).message_type(PostedMessage::NOTIFICATION);
        let notes: Vec<(i64, PostedMessage)> =
            ids.iter().map(|res_id| (*res_id, note.clone())).collect();
        MessagePoster::post_many(environment, model, &notes).await?;
        let user_fields = Self::user_fields(schema);
        if !user_fields.is_empty() {
            let names: Vec<&str> = user_fields
                .iter()
                .map(String::as_str)
                .chain(["id"])
                .collect();
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .browse(model, ids.to_vec())
                        .read(environment, &names)
                        .await
                })
                .await;
            Self::follow_users(environment, model, &rows?, &user_fields).await?;
        }
        Ok(())
    }

    async fn on_written(
        environment: &mut Environment,
        model: &str,
        previous: &[FieldValues],
    ) -> Result<(), OrmError> {
        if !Self::ready(environment).await {
            return Ok(());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let tracked: Vec<String> = TrackingValues::tracked_fields(schema)
            .iter()
            .map(|field| field.name.clone())
            .collect();
        let ids: Vec<i64> = previous
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect();
        if ids.is_empty() || previous.iter().all(|row| row.len() <= 1) {
            return Ok(());
        }
        let names: Vec<&str> = tracked.iter().map(String::as_str).chain(["id"]).collect();
        let current = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, ids)
                    .read(environment, &names)
                    .await
            })
            .await;
        let current = current?;
        let previous_by_id: HashMap<i64, &FieldValues> = previous
            .iter()
            .filter_map(|before| Some((before.get("id").and_then(Value::as_integer)?, before)))
            .collect();
        let records: Vec<(&FieldValues, &FieldValues)> = current
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                Some((*previous_by_id.get(&id)?, row))
            })
            .collect();
        let changes = TrackingValues::changes_many(environment, schema, &records).await?;
        let mut changed_rows = Vec::new();
        let mut notes = Vec::new();
        for ((_, row), tracking) in records.iter().zip(changes) {
            let Some(res_id) = row.get("id").and_then(Value::as_integer) else {
                continue;
            };
            if tracking.is_empty() {
                continue;
            }
            changed_rows.push((*row).clone());
            notes.push((
                res_id,
                PostedMessage::note("")
                    .message_type(PostedMessage::NOTIFICATION)
                    .tracking(tracking),
            ));
        }
        let changed_users: Vec<String> = Self::user_fields(schema)
            .into_iter()
            .filter(|name| previous.iter().any(|before| before.contains(name)))
            .collect();
        Self::follow_users(environment, model, &changed_rows, &changed_users).await?;
        MessagePoster::post_many(environment, model, &notes).await?;
        Ok(())
    }

    async fn on_unlinking(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                for (target, model_field) in [
                    (Self::MESSAGE_MODEL, "model"),
                    (FollowerSubscriptions::MODEL, "res_model"),
                    (Self::ACTIVITY_MODEL, "res_model"),
                ] {
                    let domain = crisol_core::DomainParser::parse(&json!([
                        [model_field, "=", model],
                        ["res_id", "in", ids]
                    ]))?;
                    let mut options = crisol_orm::SearchOptions::new();
                    if target == Self::ACTIVITY_MODEL {
                        options = options.include_archived();
                    }
                    let found = environment.search(target, &domain, &options).await?;
                    found.unlink(environment).await?;
                }
                Ok::<(), OrmError>(())
            })
            .await
    }

    /// Tracked many2one fields to users: their users follow the record
    /// (Odoo's `_message_auto_subscribe_followers`).
    fn user_fields(schema: &ModelSchema) -> Vec<String> {
        TrackingValues::tracked_fields(schema)
            .into_iter()
            .filter(|field| {
                matches!(&field.kind, FieldKind::Many2one { comodel, .. } if comodel == Self::USER_MODEL)
            })
            .map(|field| field.name.clone())
            .collect()
    }

    /// The users set in the user fields of the records follow them: one
    /// read of their contacts and one subscription per contact.
    async fn follow_users(
        environment: &mut Environment,
        model: &str,
        rows: &[FieldValues],
        user_fields: &[String],
    ) -> Result<(), OrmError> {
        let mut records_by_user: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
        for row in rows {
            let Some(res_id) = row.get("id").and_then(Value::as_integer) else {
                continue;
            };
            for field_name in user_fields {
                if let Some(user_id) = row.get(field_name).and_then(Value::as_integer) {
                    records_by_user.entry(user_id).or_default().insert(res_id);
                }
            }
        }
        if records_by_user.is_empty() {
            return Ok(());
        }
        let partners = CurrentPartner::of_users(
            environment,
            &records_by_user.keys().copied().collect::<Vec<i64>>(),
        )
        .await?;
        for (user_id, res_ids) in records_by_user {
            if let Some(partner_id) = partners.get(&user_id) {
                let res_ids: Vec<i64> = res_ids.into_iter().collect();
                FollowerSubscriptions::subscribe(
                    environment,
                    model,
                    &res_ids,
                    &[*partner_id],
                    None,
                )
                .await?;
            }
        }
        Ok(())
    }
}

impl RecordObserver for ThreadObserver {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.inherits_from(Self::MIXIN)
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        TrackingValues::tracked_fields(schema)
            .iter()
            .map(|field| field.name.clone())
            .collect()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::on_created(environment, model, ids))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = values;
        Box::pin(Self::on_written(environment, model, previous))
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::on_unlinking(environment, model, ids))
    }
}
