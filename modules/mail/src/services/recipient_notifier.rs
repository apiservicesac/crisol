use std::collections::{BTreeMap, BTreeSet};

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crisol_module_base::services::{GroupImplication, NewUserGroups, XmlReferences};

use super::{EmailLayout, PostedMessage};

/// Tells the people a new message concerns (Odoo's `_notify_thread`): the
/// followers of the record subscribed to its subtype and the partners it
/// names (mentions), but not its author. Users who chose the inbox get an
/// inbox notification; everyone else with an email gets it by email, through
/// one `mail.mail` queued for all of them. Notes and other internal
/// subtypes only reach internal users.
pub struct RecipientNotifier;

impl RecipientNotifier {
    pub const NOTIFICATION_MODEL: &'static str = "mail.notification";
    pub const FOLLOWER_MODEL: &'static str = "mail.followers";
    pub const SUBTYPE_MODEL: &'static str = "mail.message.subtype";
    pub const USER_MODEL: &'static str = "res.users";
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const MAIL_MODEL: &'static str = "mail.mail";
    pub const INBOX: &'static str = "inbox";
    pub const EMAIL: &'static str = "email";

    pub async fn notify(
        environment: &mut Environment,
        message_id: i64,
        model: &str,
        res_id: i64,
        subtype_id: i64,
        posted: &PostedMessage,
        author_id: Option<i64>,
    ) -> Result<(), OrmError> {
        environment.enter_sudo();
        let notified = Self::notify_as_superuser(
            environment,
            message_id,
            model,
            res_id,
            subtype_id,
            posted,
            author_id,
        )
        .await;
        environment.leave_sudo();
        notified
    }

    async fn notify_as_superuser(
        environment: &mut Environment,
        message_id: i64,
        model: &str,
        res_id: i64,
        subtype_id: i64,
        posted: &PostedMessage,
        author_id: Option<i64>,
    ) -> Result<(), OrmError> {
        let mut recipients: BTreeSet<i64> = posted.partner_ids.iter().copied().collect();
        if posted.notify_followers {
            recipients
                .extend(Self::subscribed_followers(environment, model, res_id, subtype_id).await?);
        }
        if let Some(author_id) = author_id {
            recipients.remove(&author_id);
        }
        if recipients.is_empty() {
            return Ok(());
        }
        let users = Self::user_preferences(environment, &recipients).await?;
        if Self::is_internal(environment, subtype_id).await? {
            recipients.retain(|partner_id| users.get(partner_id).is_some_and(|user| !user.1));
        }
        let mut inbox = Vec::new();
        let mut by_email = Vec::new();
        for partner_id in recipients {
            match users.get(&partner_id) {
                Some((preference, _)) if preference == Self::INBOX => inbox.push(partner_id),
                _ => by_email.push(partner_id),
            }
        }
        let mut notifications: Vec<FieldValues> = inbox
            .iter()
            .map(|partner_id| Self::notification(message_id, *partner_id, author_id, Self::INBOX))
            .collect();
        let by_email = Self::with_email(environment, &by_email).await?;
        if !by_email.is_empty() {
            let mail_id =
                Self::queue_email(environment, message_id, model, res_id, posted, &by_email)
                    .await?;
            notifications.extend(by_email.iter().map(|partner_id| {
                Self::notification(message_id, *partner_id, author_id, Self::EMAIL)
                    .with("mail_mail_id", mail_id)
            }));
        }
        if !notifications.is_empty() {
            environment
                .create(Self::NOTIFICATION_MODEL, notifications)
                .await?;
        }
        Ok(())
    }

    fn notification(
        message_id: i64,
        partner_id: i64,
        author_id: Option<i64>,
        notification_type: &str,
    ) -> FieldValues {
        let mut values = FieldValues::new()
            .with("mail_message_id", message_id)
            .with("res_partner_id", partner_id)
            .with("notification_type", notification_type)
            .with("is_read", notification_type != Self::INBOX);
        if let Some(author_id) = author_id {
            values.insert("author_id", Value::Integer(author_id));
        }
        values
    }

    /// The followers of the record who follow the subtype.
    async fn subscribed_followers(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        subtype_id: i64,
    ) -> Result<Vec<i64>, OrmError> {
        let domain = crisol_core::DomainParser::parse(&json!([
            ["res_model", "=", model],
            ["res_id", "=", res_id],
            ["subtype_ids", "in", [subtype_id]],
            ["partner_id.active", "=", true]
        ]))?;
        let rows = environment
            .search_read(
                Self::FOLLOWER_MODEL,
                &domain,
                &["partner_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("partner_id").and_then(Value::as_integer))
            .collect())
    }

    /// For each recipient who is an active user: their notification
    /// preference and whether they are not an internal user (Odoo's `share`).
    async fn user_preferences(
        environment: &mut Environment,
        partner_ids: &BTreeSet<i64>,
    ) -> Result<BTreeMap<i64, (String, bool)>, OrmError> {
        let domain = crisol_core::DomainParser::parse(&json!([[
            "partner_id",
            "in",
            partner_ids.iter().collect::<Vec<_>>()
        ]]))?;
        let rows = environment
            .search_read(
                Self::USER_MODEL,
                &domain,
                &["partner_id", "notification_type", "group_ids"],
                &SearchOptions::new(),
            )
            .await?;
        let internal = XmlReferences::record_id(environment, NewUserGroups::INTERNAL_USER).await?;
        let mut preferences = BTreeMap::new();
        for row in rows {
            let Some(partner_id) = row.get("partner_id").and_then(Value::as_integer) else {
                continue;
            };
            let preference = row
                .get("notification_type")
                .and_then(Value::as_text)
                .unwrap_or(Self::EMAIL)
                .to_owned();
            let groups = match row.get("group_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            };
            let share = !GroupImplication::all_implied(environment, &groups)
                .await?
                .contains(&internal);
            preferences.insert(partner_id, (preference, share));
        }
        Ok(preferences)
    }

    async fn is_internal(environment: &mut Environment, subtype_id: i64) -> Result<bool, OrmError> {
        let rows = environment
            .browse(Self::SUBTYPE_MODEL, vec![subtype_id])
            .read(environment, &["internal"])
            .await?;
        Ok(matches!(
            rows.first().and_then(|row| row.get("internal")),
            Some(Value::Boolean(true))
        ))
    }

    async fn with_email(
        environment: &mut Environment,
        partner_ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if partner_ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = environment
            .browse(Self::PARTNER_MODEL, partner_ids.to_vec())
            .read(environment, &["id", "email"])
            .await?;
        Ok(rows
            .iter()
            .filter(|row| {
                row.get("email")
                    .and_then(Value::as_text)
                    .is_some_and(|email| email.contains('@'))
            })
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect())
    }

    async fn queue_email(
        environment: &mut Environment,
        message_id: i64,
        model: &str,
        res_id: i64,
        posted: &PostedMessage,
        partner_ids: &[i64],
    ) -> Result<i64, OrmError> {
        let body_html = EmailLayout::notification(environment, model, res_id, &posted.body).await?;
        let subject = match &posted.subject {
            Some(subject) => subject.clone(),
            None => environment
                .display_names(model, &[res_id])
                .await?
                .remove(&res_id)
                .unwrap_or_default(),
        };
        let mail = FieldValues::new()
            .with("subject", subject)
            .with("mail_message_id", message_id)
            .with("body_html", body_html)
            .with("recipient_ids", Value::Ids(partner_ids.to_vec()))
            .with("is_notification", true)
            .with("auto_delete", true);
        Ok(environment
            .create(Self::MAIL_MODEL, vec![mail])
            .await?
            .ids()[0])
    }
}
