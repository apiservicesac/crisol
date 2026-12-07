use std::time::Duration;

use crisol_core::CodeTerm;
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use super::{EgressPolicy, MailDeliveryFailure, OutgoingEmail, SmtpSettings};

/// Talks SMTP with `lettre`: Odoo's `ir.mail_server` `connect`, `send_email`
/// and `test_smtp_connection`. Nothing here touches the database.
pub struct SmtpDelivery;

impl SmtpDelivery {
    /// The longest wait for the server, per command.
    pub const TIMEOUT: Duration = Duration::from_secs(30);
    /// The name given in `EHLO`.
    pub const HELLO_NAME: &'static str = "crisol";
    pub const SUCCESSFUL_TEST: CodeTerm = CodeTerm::new(
        "base",
        "Connection Test Successful!",
        "modules/base/src/services/smtp_delivery.rs",
    );

    /// Connects, greets and authenticates, then quits.
    pub async fn test_connection(settings: &SmtpSettings) -> Result<(), MailDeliveryFailure> {
        let transport = Self::transport(settings).await?;
        match transport.test_connection().await {
            Ok(true) => Ok(()),
            Ok(false) => Err(MailDeliveryFailure::temporary(format!(
                "Connection Test Failed! The server {}:{} did not answer.",
                settings.host, settings.port
            ))),
            Err(error) => Err(Self::failure(&error)),
        }
    }

    pub async fn send(
        settings: &SmtpSettings,
        email: &OutgoingEmail,
    ) -> Result<(), MailDeliveryFailure> {
        let message = Self::message(email)?;
        let transport = Self::transport(settings).await?;
        transport
            .send(message)
            .await
            .map(|_| ())
            .map_err(|error| Self::failure(&error))
    }

    /// The connection to the server: to the address the process's
    /// `EgressPolicy` allows (resolved once, so the name cannot change in
    /// between), with TLS checked against the configured host name.
    async fn transport(
        settings: &SmtpSettings,
    ) -> Result<AsyncSmtpTransport<Tokio1Executor>, MailDeliveryFailure> {
        let address = EgressPolicy::process()
            .resolve(&settings.host, settings.port)
            .await
            .map_err(|failure| MailDeliveryFailure {
                reason: failure.reason,
                temporary: failure.temporary,
            })?
            .first()
            .map(|address| address.ip().to_string())
            .ok_or_else(|| {
                MailDeliveryFailure::temporary(format!("cannot resolve {}", settings.host))
            })?;
        let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(address.as_str())
            .port(settings.port)
            .timeout(Some(Self::TIMEOUT))
            .hello_name(lettre::transport::smtp::extension::ClientId::Domain(
                Self::HELLO_NAME.to_owned(),
            ));
        if settings.encryption != SmtpSettings::NO_ENCRYPTION {
            let parameters = TlsParameters::builder(settings.host.clone())
                .dangerous_accept_invalid_certs(!settings.validates_certificate())
                .dangerous_accept_invalid_hostnames(!settings.validates_certificate())
                .build()
                .map_err(|error| MailDeliveryFailure::permanent(error.to_string()))?;
            let tls = match settings.encryption.as_str() {
                SmtpSettings::SSL | SmtpSettings::SSL_STRICT => Tls::Wrapper(parameters),
                _ => Tls::Required(parameters),
            };
            builder = builder.tls(tls);
        }
        if let (Some(user), Some(password)) = (&settings.user, &settings.password) {
            builder = builder.credentials(Credentials::new(user.clone(), password.clone()));
        }
        Ok(builder.build())
    }

    fn message(email: &OutgoingEmail) -> Result<Message, MailDeliveryFailure> {
        let mailbox = |address: &str| {
            address.parse::<Mailbox>().map_err(|error| {
                MailDeliveryFailure::permanent(format!("Invalid address \"{address}\": {error}"))
            })
        };
        let mut builder = Message::builder()
            .from(mailbox(&email.email_from)?)
            .subject(email.subject.clone());
        for address in &email.email_to {
            builder = builder.to(mailbox(address)?);
        }
        for address in &email.email_cc {
            builder = builder.cc(mailbox(address)?);
        }
        if let Some(reply_to) = &email.reply_to {
            builder = builder.reply_to(mailbox(reply_to)?);
        }
        if let Some(message_id) = &email.message_id {
            builder = builder.message_id(Some(message_id.clone()));
        }
        let alternative = MultiPart::alternative()
            .singlepart(SinglePart::plain(Self::plain_text(&email.body_html)))
            .singlepart(SinglePart::html(email.body_html.clone()));
        let body = if email.attachments.is_empty() {
            alternative
        } else {
            let mut mixed = MultiPart::mixed().multipart(alternative);
            for attachment in &email.attachments {
                let content_type = ContentType::parse(&attachment.mimetype).unwrap_or(
                    ContentType::parse("application/octet-stream")
                        .map_err(|error| MailDeliveryFailure::permanent(error.to_string()))?,
                );
                mixed = mixed.singlepart(
                    Attachment::new(attachment.name.clone())
                        .body(attachment.content.clone(), content_type),
                );
            }
            mixed
        };
        builder
            .multipart(body)
            .map_err(|error| MailDeliveryFailure::permanent(error.to_string()))
    }

    /// The text of an HTML body: tags dropped, paragraphs and line breaks
    /// kept, entities of the sanitizer decoded.
    fn plain_text(html: &str) -> String {
        let mut text = String::with_capacity(html.len());
        let mut in_tag = false;
        let mut tag = String::new();
        for character in html.chars() {
            match (in_tag, character) {
                (false, '<') => {
                    in_tag = true;
                    tag.clear();
                }
                (true, '>') => {
                    in_tag = false;
                    let name = tag
                        .trim_start_matches('/')
                        .split_whitespace()
                        .next()
                        .unwrap_or_default();
                    if matches!(name, "br" | "br/" | "p" | "div" | "li" | "tr") {
                        text.push('\n');
                    }
                }
                (true, other) => tag.push(other),
                (false, other) => text.push(other),
            }
        }
        text.replace("&nbsp;", " ")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&")
            .trim()
            .to_owned()
    }

    fn failure(error: &lettre::transport::smtp::Error) -> MailDeliveryFailure {
        let reason = error.to_string();
        if error.is_permanent() {
            MailDeliveryFailure::permanent(reason)
        } else {
            MailDeliveryFailure::temporary(reason)
        }
    }
}
