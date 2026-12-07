use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::{MailServer, ReflectedModel};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{MailQueue, TemplateMailer};

/// `mail.template`: an email written once and rendered for a record of its
/// model: QWeb in the body, `{{ object.name }}` in the other texts (see
/// `QwebTemplateRenderer`). The body is kept as written, directives
/// included; the email it renders is sanitized.
#[model(
    name = "mail.template",
    description = "Email Templates",
    order = "name"
)]
pub struct MailTemplate {
    pub id: i64,
    #[field(string = "Name", translate)]
    pub name: Option<String>,
    #[field(
        string = "Template description",
        text,
        translate,
        help = "This field is used for internal description of the template's usage."
    )]
    pub description: Option<String>,
    #[field(default = true)]
    pub active: bool,
    #[field(string = "Applies to", on_delete = "cascade")]
    pub model_id: Option<Many2one<ReflectedModel>>,
    #[field(string = "Related Document Model", related = "model_id.model", store)]
    pub model: Option<String>,
    #[field(
        string = "Subject",
        translate,
        help = "Subject (placeholders may be used here)"
    )]
    pub subject: Option<String>,
    #[field(
        string = "Send From",
        help = "Sender address (placeholders may be used here). If not set, the default value will be the author's email alias if configured, or email address."
    )]
    pub email_from: Option<String>,
    #[field(
        string = "Default Recipients",
        help = "Default recipients of the record:\n- partner (using id on a partner or the partner_id field) OR\n- email (using email_from or email field)"
    )]
    pub use_default_to: bool,
    #[field(
        string = "To (Emails)",
        help = "Comma-separated recipient addresses (placeholders may be used here)"
    )]
    pub email_to: Option<String>,
    #[field(
        string = "To (Partners)",
        help = "Comma-separated ids of recipient partners (placeholders may be used here)"
    )]
    pub partner_to: Option<String>,
    #[field(
        string = "Cc",
        help = "Carbon copy recipients (placeholders may be used here)"
    )]
    pub email_cc: Option<String>,
    #[field(
        string = "Reply To",
        help = "Email address to which replies will be redirected when sending emails in mass; only used when the reply is not logged in the original discussion thread."
    )]
    pub reply_to: Option<String>,
    #[field(string = "Body", text, translate)]
    pub body_html: Option<String>,
    #[field(
        string = "Language",
        help = "Optional translation language (ISO code) to select when sending out an email. If not set, the english version will be used. This should usually be a placeholder expression that provides the appropriate language, e.g. {{ object.partner_id.lang }}."
    )]
    pub lang: Option<String>,
    #[field(
        string = "Outgoing Mail Server",
        on_delete = "set_null",
        help = "Optional preferred server for outgoing mails. If not set, the highest priority one will be used."
    )]
    pub mail_server_id: Option<Many2one<MailServer>>,
    #[field(
        string = "Auto Delete",
        default = true,
        help = "This option permanently removes any track of email after it's been sent, including from the Technical menu in the Settings, in order to preserve storage space of your Crisol database."
    )]
    pub auto_delete: bool,
}

#[methods]
impl MailTemplate {
    /// Renders the template for a record and queues the email (Odoo's
    /// `send_mail`): `{"res_id": .., "force_send": false}`; answers the
    /// `mail.mail` id.
    #[api(write)]
    async fn send_mail(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let res_id = arguments
            .get("res_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();
        let mut mail_ids = Vec::with_capacity(records.len());
        for template_id in records.ids() {
            mail_ids.push(
                TemplateMailer::send_mail(environment, *template_id, res_id, &Json::Null).await?,
            );
        }
        if arguments.get("force_send").and_then(Json::as_bool) == Some(true) {
            MailQueue::send(environment, &mail_ids).await?;
        }
        Ok(Json::from(mail_ids.first().copied().unwrap_or_default()))
    }
}
