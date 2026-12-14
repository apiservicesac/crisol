use crisol_core::{CodeTerm, ExternalIdentifier, UserMessage};
use crisol_module_base::services::{ActionResponse, DisplayNotification};
use crisol_module_mail::services::{MailQueue, TemplateMailer};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use super::PortalAccess;
use crate::PortalModule;

pub struct PortalShares;

impl PortalShares {
    pub const TEMPLATE: ExternalIdentifier =
        ExternalIdentifier::from_static("portal.portal_share_template");
    pub const NOT_SHAREABLE: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "This kind of document cannot be shared by link.",
        file!(),
    );
    pub const NO_RECIPIENTS: CodeTerm =
        CodeTerm::new(PortalModule::NAME, "Choose who receives the link.", file!());
    pub const SENT: CodeTerm = CodeTerm::new(PortalModule::NAME, "The link was sent.", file!());
    pub const DELIVERY_FAILED: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "The email could not be delivered: %s",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::NOT_SHAREABLE,
        Self::NO_RECIPIENTS,
        Self::SENT,
        Self::DELIVERY_FAILED,
    ];

    pub async fn send(
        environment: &mut Environment,
        model: &str,
        id: i64,
        partners: &[i64],
        note: &str,
    ) -> Result<Json, OrmError> {
        if !PortalAccess::shares_tokens(environment, model) {
            return Err(environment.user_error(Self::NOT_SHAREABLE));
        }
        if partners.is_empty() {
            return Err(environment.user_error(Self::NO_RECIPIENTS));
        }
        environment
            .browse(model, vec![id])
            .read(environment, &["id"])
            .await?;
        let link = PortalAccess::share_url(environment, model, id).await?;
        let record_name = environment
            .display_names(model, &[id])
            .await?
            .into_iter()
            .next()
            .map(|(_, name)| name)
            .unwrap_or_default();
        let template = environment.reference(&Self::TEMPLATE).await?;
        let context = json!({"share_link": link, "record_name": record_name, "note": note});
        for partner in partners {
            let mail = TemplateMailer::send_mail(environment, template, *partner, &context).await?;
            MailQueue::send(environment, &[mail]).await?;
            if let Some(reason) = MailQueue::failure(environment, mail).await? {
                return Err(environment
                    .user_error(UserMessage::new(Self::DELIVERY_FAILED).argument(reason)));
            }
        }
        Ok(ActionResponse::Notification(DisplayNotification::success(
            environment.translate(&Self::SENT),
        ))
        .into())
    }
}
