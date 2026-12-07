use std::collections::{BTreeMap, BTreeSet};

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crisol_module_base::services::{GroupImplication, NewUserGroups, XmlReferences};

use super::{EmailLayout, PostedMessage};

/// Tells the people new messages concern (Odoo's `_notify_thread`): the
/// followers of each record subscribed to the message's subtype and the
/// partners it names (mentions), but not its author. Users who chose the
/// inbox get an inbox notification; everyone else with an email gets it by
/// email, through one `mail.mail` per message queued for all of them.
/// Notes and other internal subtypes only reach internal users. The
/// followers, users and addresses of all the messages are read together.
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

    /// `messages`: `(message id, record id, subtype id, what was posted)`.
    pub async fn notify_many(
        environment: &mut Environment,
        model: &str,
        messages: &[(i64, i64, i64, &PostedMessage)],
        author_id: Option<i64>,
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                Self::notify_as_superuser(environment, model, messages, author_id).await
            })
            .await
    }

    async fn notify_as_superuser(
        environment: &mut Environment,
        model: &str,
        messages: &[(i64, i64, i64, &PostedMessage)],
        author_id: Option<i64>,
    ) -> Result<(), OrmError> {
        let followers = Self::subscribed_followers(environment, model, messages).await?;
        let mut recipients: Vec<BTreeSet<i64>> = messages
            .iter()
            .map(|(_, res_id, subtype_id, posted)| {
                let mut partners: BTreeSet<i64> = posted.partner_ids.iter().copied().collect();
                if posted.notify_followers {
                    partners.extend(
                        followers
                            .get(&(*res_id, *subtype_id))
                            .into_iter()
                            .flatten()
                            .copied(),
                    );
                }
                if let Some(author_id) = author_id {
                    partners.remove(&author_id);
                }
                partners
            })
            .collect();
        let everyone: BTreeSet<i64> = recipients.iter().flatten().copied().collect();
        if everyone.is_empty() {
            return Ok(());
        }
        let users = Self::user_preferences(environment, &everyone).await?;
        let subtypes: BTreeSet<i64> = messages.iter().map(|message| message.2).collect();
        let internal_subtypes = Self::internal_subtypes(environment, &subtypes).await?;
        for (partners, message) in recipients.iter_mut().zip(messages) {
            if internal_subtypes.contains(&message.2) {
                partners.retain(|partner_id| users.get(partner_id).is_some_and(|user| !user.1));
            }
        }
        let by_email: Vec<i64> = recipients
            .iter()
            .flatten()
            .filter(|partner_id| {
                !matches!(users.get(partner_id), Some((preference, _)) if preference == Self::INBOX)
            })
            .copied()
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .collect();
        let with_email = Self::with_email(environment, &by_email).await?;
        let mut notifications = Vec::new();
        for (partners, (message_id, res_id, _, posted)) in recipients.iter().zip(messages) {
            let mut emailed = Vec::new();
            for partner_id in partners {
                match users.get(partner_id) {
                    Some((preference, _)) if preference == Self::INBOX => notifications.push(
                        Self::notification(*message_id, *partner_id, author_id, Self::INBOX),
                    ),
                    _ if with_email.contains(partner_id) => emailed.push(*partner_id),
                    _ => {}
                }
            }
            if emailed.is_empty() {
                continue;
            }
            let mail_id =
                Self::queue_email(environment, *message_id, model, *res_id, posted, &emailed)
                    .await?;
            notifications.extend(emailed.iter().map(|partner_id| {
                Self::notification(*message_id, *partner_id, author_id, Self::EMAIL)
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

    /// The active followers of the messages' records, by record and
    /// subtype they follow, in one search.
    async fn subscribed_followers(
        environment: &mut Environment,
        model: &str,
        messages: &[(i64, i64, i64, &PostedMessage)],
    ) -> Result<BTreeMap<(i64, i64), Vec<i64>>, OrmError> {
        let notifying: Vec<&(i64, i64, i64, &PostedMessage)> = messages
            .iter()
            .filter(|message| message.3.notify_followers)
            .collect();
        if notifying.is_empty() {
            return Ok(BTreeMap::new());
        }
        let res_ids: BTreeSet<i64> = notifying.iter().map(|message| message.1).collect();
        let subtypes: BTreeSet<i64> = notifying.iter().map(|message| message.2).collect();
        let domain = crisol_core::DomainParser::parse(&json!([
            ["res_model", "=", model],
            ["res_id", "in", res_ids],
            ["subtype_ids", "in", subtypes],
            ["partner_id.active", "=", true]
        ]))?;
        let rows = environment
            .search_read(
                Self::FOLLOWER_MODEL,
                &domain,
                &["res_id", "partner_id", "subtype_ids"],
                &SearchOptions::new(),
            )
            .await?;
        let mut followers: BTreeMap<(i64, i64), Vec<i64>> = BTreeMap::new();
        for row in rows {
            let (Some(res_id), Some(partner_id)) = (
                row.get("res_id").and_then(Value::as_integer),
                row.get("partner_id").and_then(Value::as_integer),
            ) else {
                continue;
            };
            let Some(Value::Ids(followed)) = row.get("subtype_ids") else {
                continue;
            };
            for subtype_id in followed.iter().filter(|id| subtypes.contains(id)) {
                followers
                    .entry((res_id, *subtype_id))
                    .or_default()
                    .push(partner_id);
            }
        }
        Ok(followers)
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
        if rows.is_empty() {
            return Ok(BTreeMap::new());
        }
        let internal = XmlReferences::record_id(environment, NewUserGroups::INTERNAL_USER).await?;
        let internal_groups = GroupImplication::implying(environment, internal).await?;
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
            let share = match row.get("group_ids") {
                Some(Value::Ids(ids)) => !ids.iter().any(|id| internal_groups.contains(id)),
                _ => true,
            };
            preferences.insert(partner_id, (preference, share));
        }
        Ok(preferences)
    }

    /// The subtypes among these that only reach internal users.
    async fn internal_subtypes(
        environment: &mut Environment,
        subtype_ids: &BTreeSet<i64>,
    ) -> Result<BTreeSet<i64>, OrmError> {
        let rows = environment
            .browse(Self::SUBTYPE_MODEL, subtype_ids.iter().copied().collect())
            .read(environment, &["id", "internal"])
            .await?;
        Ok(rows
            .iter()
            .filter(|row| matches!(row.get("internal"), Some(Value::Boolean(true))))
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect())
    }

    async fn with_email(
        environment: &mut Environment,
        partner_ids: &[i64],
    ) -> Result<BTreeSet<i64>, OrmError> {
        if partner_ids.is_empty() {
            return Ok(BTreeSet::new());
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
