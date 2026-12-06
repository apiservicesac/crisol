use std::sync::Arc;

use crisol_core::{CodeTerm, ModelExtension, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::jobs::MailQueueJob;
use crate::models::{
    Activity, ActivityMixin, ActivityType, Follower, Mail, MailTemplate, MailThread, Message,
    MessageSubtype, Notification, TrackingValue, UserNotificationPreference,
};
use crate::services::{ActivityCompletion, ActivityObserver, MailQueueTrigger, ThreadObserver};

/// Registers the messaging models, the chatter of contacts, the mail queue
/// and their data, views, menus and translations.
pub struct MailModule;

impl MailModule {
    pub const NAME: &'static str = "mail";
    pub const DEPENDS: [&'static str; 1] = ["base"];
    pub const PARTNER_MODEL: &'static str = "res.partner";

    /// Contacts get the chatter and activities, and log changes of their
    /// name, email, phone, company and tax ID as in Odoo (Crisol has no salesperson yet).
    fn partner_extension() -> ModelExtension {
        ModelExtension::new(Self::PARTNER_MODEL)
            .inherit(MailThread::NAME)
            .inherit(ActivityMixin::NAME)
            .tracking("name", 1)
            .tracking("email", 1)
            .tracking("phone", 2)
            .tracking("parent_id", 3)
            .tracking("vat", 5)
    }
}

impl Module for MailModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Messages, followers, activities and outgoing emails",
        )
        .depends(&Self::DEPENDS)
        .shortdesc("Discuss")
        .description("The chatter of records: messages, notes, followers, activities and tracked changes, with the inbox and the outgoing mail queue.")
        .author("Crisol")
        .category("Productivity/Discuss")
        .license("Other OSI approved licence")
        .icon("message-square")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(MessageSubtype::definition());
        registry.model(Message::definition());
        registry.model(TrackingValue::definition());
        registry.model(Follower::definition());
        registry.model(Notification::definition());
        registry.model(ActivityType::definition());
        registry.model(Activity::definition());
        registry.model(Mail::definition());
        registry.model(MailTemplate::definition());
        registry.model(MailThread::definition());
        registry.model(ActivityMixin::definition());
        registry.extend(Self::partner_extension());
        registry.extend(UserNotificationPreference::extension());
        MailThread::register_methods(registry);
        ActivityMixin::register_methods(registry);
        Activity::register_methods(registry);
        Notification::register_methods(registry);
        Mail::register_methods(registry);
        MailTemplate::register_methods(registry);
        registry.record_observer(Arc::new(ThreadObserver));
        registry.record_observer(Arc::new(ActivityObserver));
        registry.record_observer(Arc::new(MailQueueTrigger));
        registry.job_handler(MailQueueJob::NAME, Arc::new(MailQueueJob));
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/mail_message_subtype_data.xml",
                include_str!("../data/mail_message_subtype_data.xml"),
            ),
            ModuleDataFile::new(
                "data/mail_activity_type_data.xml",
                include_str!("../data/mail_activity_type_data.xml"),
            ),
            ModuleDataFile::new(
                "data/ir_cron_data.xml",
                include_str!("../data/ir_cron_data.xml"),
            ),
            ModuleDataFile::new(
                "security/mail_security.xml",
                include_str!("../security/mail_security.xml"),
            ),
            ModuleDataFile::new(
                "views/mail_message_views.xml",
                include_str!("../views/mail_message_views.xml"),
            ),
            ModuleDataFile::new(
                "views/mail_activity_views.xml",
                include_str!("../views/mail_activity_views.xml"),
            ),
            ModuleDataFile::new(
                "views/mail_mail_views.xml",
                include_str!("../views/mail_mail_views.xml"),
            ),
            ModuleDataFile::new(
                "views/mail_template_views.xml",
                include_str!("../views/mail_template_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_users_views.xml",
                include_str!("../views/res_users_views.xml"),
            ),
            ModuleDataFile::new(
                "views/mail_menus.xml",
                include_str!("../views/mail_menus.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/mail.pot", include_str!("../i18n/mail.pot")),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = vec![ThreadObserver::CREATED, ActivityObserver::ASSIGNED];
        terms.extend(ActivityCompletion::MESSAGES);
        terms
    }
}
