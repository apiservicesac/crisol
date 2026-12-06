use crisol_core::{CodeTerm, FieldKind, FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{ChangeFuture, Environment, ModelSchema, OrmError, RecordObserver};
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
        for res_id in ids {
            MessagePoster::post(environment, model, *res_id, &note).await?;
        }
        let user_fields = Self::user_fields(schema);
        if !user_fields.is_empty() {
            let names: Vec<&str> = user_fields
                .iter()
                .map(String::as_str)
                .chain(["id"])
                .collect();
            environment.enter_sudo();
            let rows = environment
                .browse(model, ids.to_vec())
                .read(environment, &names)
                .await;
            environment.leave_sudo();
            for row in rows? {
                Self::follow_users(environment, model, &row, &user_fields).await?;
            }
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
        environment.enter_sudo();
        let current = environment
            .browse(model, ids)
            .read(environment, &names)
            .await;
        environment.leave_sudo();
        let user_fields = Self::user_fields(schema);
        for row in current? {
            let id = row.get("id").and_then(Value::as_integer);
            let Some(before) = previous
                .iter()
                .find(|before| before.get("id").and_then(Value::as_integer) == id)
            else {
                continue;
            };
            let Some(res_id) = id else {
                continue;
            };
            let changes = TrackingValues::changes(environment, schema, before, &row).await?;
            if changes.is_empty() {
                continue;
            }
            let changed_users: Vec<String> = user_fields
                .iter()
                .filter(|name| before.contains(name))
                .cloned()
                .collect();
            Self::follow_users(environment, model, &row, &changed_users).await?;
            let note = PostedMessage::note("")
                .message_type(PostedMessage::NOTIFICATION)
                .tracking(changes);
            MessagePoster::post(environment, model, res_id, &note).await?;
        }
        Ok(())
    }

    async fn on_unlinking(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        environment.enter_sudo();
        let deleted = async {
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
        }
        .await;
        environment.leave_sudo();
        deleted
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

    async fn follow_users(
        environment: &mut Environment,
        model: &str,
        row: &FieldValues,
        user_fields: &[String],
    ) -> Result<(), OrmError> {
        let Some(res_id) = row.get("id").and_then(Value::as_integer) else {
            return Ok(());
        };
        for field_name in user_fields {
            if let Some(user_id) = row.get(field_name).and_then(Value::as_integer)
                && let Some(partner_id) = CurrentPartner::of_user(environment, user_id).await?
            {
                FollowerSubscriptions::subscribe(
                    environment,
                    model,
                    &[res_id],
                    &[partner_id],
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
    ) -> ChangeFuture<'a> {
        Box::pin(Self::on_created(environment, model, ids))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> ChangeFuture<'a> {
        let _ = values;
        Box::pin(Self::on_written(environment, model, previous))
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> ChangeFuture<'a> {
        Box::pin(Self::on_unlinking(environment, model, ids))
    }
}
