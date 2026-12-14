use std::sync::Arc;

use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_loader::ReflectedModel;
use crisol_module_base::models::Partner;
use crisol_orm::{Attachment, AttachmentStore, Environment, OrmError, SearchOptions};
use crisol_transport::IncomingEmail;
use serde_json::{Value as Json, json};

use super::{
    EmailNormalizer, FollowerSubscriptions, IncomingSender, MailRoute, MessagePoster, PostedMessage,
};
use crate::models::{Alias, AliasDomain, Follower, Message};

pub struct MailGateway;

impl MailGateway {
    const NO_SUBJECT: &'static str = "(no subject)";

    pub async fn process(
        environment: &mut Environment,
        raw: &[u8],
        default_model: Option<&str>,
    ) -> Result<Option<(String, i64)>, OrmError> {
        let Some(email) = IncomingEmail::parse(raw) else {
            return Ok(None);
        };
        environment
            .as_superuser(async |environment| {
                Self::deliver(environment, &email, default_model).await
            })
            .await
    }

    async fn deliver(
        environment: &mut Environment,
        email: &IncomingEmail,
        default_model: Option<&str>,
    ) -> Result<Option<(String, i64)>, OrmError> {
        if let Some(message_id) = &email.message_id {
            let known = environment
                .search_count(
                    Message::NAME,
                    &Domain::equal("message_id", json!(message_id)),
                    &SearchOptions::new(),
                )
                .await?;
            if known > 0 {
                return Ok(None);
            }
        }
        let author_id = Self::author(environment, email).await?;
        let Some(route) = Self::route(environment, email, author_id, default_model).await? else {
            return Ok(None);
        };
        let (model, res_id) = match route {
            MailRoute::Thread { model, res_id } => (model, res_id),
            MailRoute::NewRecord { model, defaults } => {
                let res_id = Self::create_record(environment, &model, &defaults, email).await?;
                (model, res_id)
            }
        };
        Self::post(environment, &model, res_id, email, author_id).await?;
        Ok(Some((model, res_id)))
    }

    pub async fn route(
        environment: &mut Environment,
        email: &IncomingEmail,
        author_id: Option<i64>,
        default_model: Option<&str>,
    ) -> Result<Option<MailRoute>, OrmError> {
        if !email.references.is_empty() {
            let replied = environment
                .search_read(
                    Message::NAME,
                    &Domain::is_in("message_id", json!(email.references)).and(Domain::condition(
                        "model",
                        crisol_core::DomainOperator::NotEqual,
                        json!(false),
                    )),
                    &["model", "res_id"],
                    &SearchOptions::new()
                        .order(Order::by_descending("id"))
                        .limit(1),
                )
                .await?;
            if let Some(message) = replied.first()
                && let (Some(model), Some(res_id)) = (
                    message.get("model").and_then(Value::as_text),
                    message.get("res_id").and_then(Value::as_integer),
                )
            {
                return Ok(Some(MailRoute::Thread {
                    model: model.to_owned(),
                    res_id,
                }));
            }
        }
        for recipient in email.to.iter().chain(&email.cc) {
            if let Some(route) = Self::alias_route(environment, recipient, author_id).await? {
                return Ok(Some(route));
            }
        }
        Ok(default_model.map(|model| MailRoute::NewRecord {
            model: model.to_owned(),
            defaults: "{}".to_owned(),
        }))
    }

    async fn alias_route(
        environment: &mut Environment,
        recipient: &str,
        author_id: Option<i64>,
    ) -> Result<Option<MailRoute>, OrmError> {
        let Some((local, domain)) = recipient.split_once('@') else {
            return Ok(None);
        };
        let aliases = environment
            .search_read(
                Alias::NAME,
                &Domain::equal("alias_name", json!(local)),
                &[
                    "alias_domain_id",
                    "alias_model_id",
                    "alias_defaults",
                    "alias_force_thread_id",
                    "alias_contact",
                ],
                &SearchOptions::new().order(Order::by("id")),
            )
            .await?;
        let domain_ids: Vec<i64> = aliases
            .iter()
            .filter_map(|alias| alias.get("alias_domain_id").and_then(Value::as_integer))
            .collect();
        let domains = environment
            .display_names(AliasDomain::NAME, &domain_ids)
            .await?;
        let Some(alias) = aliases.iter().find(|alias| {
            match alias.get("alias_domain_id").and_then(Value::as_integer) {
                Some(id) => domains
                    .get(&id)
                    .is_some_and(|name| name.eq_ignore_ascii_case(domain)),
                None => true,
            }
        }) else {
            return Ok(None);
        };
        let model_id = alias
            .get("alias_model_id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let models = environment
            .browse(ReflectedModel::NAME, vec![model_id])
            .read(environment, &["model"])
            .await?;
        let Some(model) = models
            .first()
            .and_then(|row| row.get("model"))
            .and_then(Value::as_text)
            .map(str::to_owned)
        else {
            return Ok(None);
        };
        let contact = alias
            .get("alias_contact")
            .and_then(Value::as_text)
            .unwrap_or("everyone");
        let thread = alias
            .get("alias_force_thread_id")
            .and_then(Value::as_integer)
            .filter(|id| *id > 0);
        let allowed = match contact {
            "partners" => author_id.is_some(),
            "followers" => match (author_id, thread) {
                (Some(author_id), Some(res_id)) => {
                    Self::follows(environment, &model, res_id, author_id).await?
                }
                _ => false,
            },
            _ => true,
        };
        if !allowed {
            return Ok(None);
        }
        Ok(Some(match thread {
            Some(res_id) => MailRoute::Thread { model, res_id },
            None => MailRoute::NewRecord {
                model,
                defaults: alias
                    .get("alias_defaults")
                    .and_then(Value::as_text)
                    .unwrap_or("{}")
                    .to_owned(),
            },
        }))
    }

    async fn follows(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        partner_id: i64,
    ) -> Result<bool, OrmError> {
        let count = environment
            .search_count(
                Follower::NAME,
                &Domain::equal("res_model", json!(model))
                    .and(Domain::equal("res_id", json!(res_id)))
                    .and(Domain::equal("partner_id", json!(partner_id))),
                &SearchOptions::new(),
            )
            .await?;
        Ok(count > 0)
    }

    async fn author(
        environment: &mut Environment,
        email: &IncomingEmail,
    ) -> Result<Option<i64>, OrmError> {
        let Some(address) = email
            .from_address
            .as_deref()
            .and_then(EmailNormalizer::normalize)
        else {
            return Ok(None);
        };
        let found = environment
            .search(
                Partner::NAME,
                &Domain::equal("email_normalized", json!(address)),
                &SearchOptions::new().order(Order::by("id")).limit(1),
            )
            .await?;
        Ok(found.ids().first().copied())
    }

    async fn create_record(
        environment: &mut Environment,
        model: &str,
        defaults: &str,
        email: &IncomingEmail,
    ) -> Result<i64, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut values = FieldValues::new();
        if let Ok(Json::Object(defaults)) = serde_json::from_str::<Json>(defaults) {
            for (field, value) in defaults {
                if let Ok(definition) = schema.field(&field) {
                    values.insert(&field, Value::from_json(&definition.kind, &value)?);
                }
            }
        }
        let name_field = schema
            .rec_name()
            .filter(|field| {
                schema
                    .field(field)
                    .is_ok_and(|definition| definition.computation.is_none())
            })
            .unwrap_or("name")
            .to_owned();
        if schema.has_field(&name_field) && !values.contains(&name_field) {
            let subject = email
                .subject
                .clone()
                .filter(|subject| !subject.trim().is_empty());
            values.insert(
                &name_field,
                Value::Text(subject.unwrap_or_else(|| Self::NO_SUBJECT.to_owned())),
            );
        }
        if schema.has_field("email_from")
            && !values.contains("email_from")
            && let Some(email_from) = &email.email_from
        {
            values.insert("email_from", Value::Text(email_from.clone()));
        }
        if model == Partner::NAME
            && !values.contains("email")
            && let Some(address) = &email.from_address
        {
            values.insert("email", Value::Text(address.clone()));
        }
        Ok(environment.create(model, vec![values]).await?.ids()[0])
    }

    async fn post(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        email: &IncomingEmail,
        author_id: Option<i64>,
    ) -> Result<i64, OrmError> {
        let attachment_ids = Self::attachments(environment, model, res_id, email).await?;
        let mut posted = PostedMessage::new(&email.body_html, PostedMessage::DISCUSSION_SUBTYPE)
            .incoming(IncomingSender {
                author_id,
                email_from: email.email_from.clone().unwrap_or_default(),
                message_id: email.message_id.clone(),
            });
        posted.subject = email.subject.clone();
        posted.attachment_ids = attachment_ids;
        posted.email_cc = (!email.cc.is_empty()).then(|| email.cc.join(", "));
        let message_id = MessagePoster::post(environment, model, res_id, &posted).await?;
        if let Some(author_id) = author_id {
            FollowerSubscriptions::subscribe(environment, model, &[res_id], &[author_id], None)
                .await?;
        }
        Ok(message_id)
    }

    async fn attachments(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        email: &IncomingEmail,
    ) -> Result<Vec<i64>, OrmError> {
        if email.attachments.is_empty() {
            return Ok(Vec::new());
        }
        let Some(store): Option<Arc<dyn AttachmentStore>> =
            environment.services().attachment_store.clone()
        else {
            return Ok(Vec::new());
        };
        let mut rows = Vec::with_capacity(email.attachments.len());
        for attachment in &email.attachments {
            let checksum = store.store(&attachment.content).await?;
            rows.push(
                FieldValues::new()
                    .with("name", attachment.name.as_str())
                    .with("res_model", model)
                    .with("res_id", res_id)
                    .with("checksum", checksum)
                    .with(
                        "file_size",
                        i64::try_from(attachment.content.len()).unwrap_or(i64::MAX),
                    )
                    .with("mimetype", attachment.mimetype.as_str()),
            );
        }
        Ok(environment
            .create(Attachment::NAME, rows)
            .await?
            .ids()
            .to_vec())
    }
}
