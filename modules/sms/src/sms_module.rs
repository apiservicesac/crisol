use std::sync::Arc;

use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::jobs::{SentSmsCleanup, SmsQueueJob};
use crate::models::{
    MessageSms, NotificationSms, Sms, SmsComposer, SmsSettings, SmsTemplate, ThreadSms,
};
use crate::services::{SmsComposition, SmsQueueTrigger, SmsSendingLimit};

/// Registers the SMS queue, templates and composer, the SMS messages and
/// notifications of the chatter, the gateway settings and their screens.
pub struct SmsModule;

impl SmsModule {
    pub const NAME: &'static str = "sms";
    pub const DEPENDS: [&'static str; 3] = ["base", "mail", "phone_validation"];
}

impl Module for SmsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, env!("CARGO_PKG_VERSION"), "SMS Text Messaging")
            .depends(&Self::DEPENDS)
            .auto_install()
            .shortdesc("SMS gateway")
            .description(
                "Send text messages to contacts through the SMS gateway configured in the settings, and log them in the chatter.",
            )
            .author("Crisol")
            .category("Hidden/Tools")
            .license("Other OSI approved licence")
            .icon("message-square-text")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Sms::definition());
        registry.model(SmsTemplate::definition());
        registry.model(SmsComposer::definition());
        registry.extend(MessageSms::extension());
        registry.extend(NotificationSms::extension());
        registry.extend(ThreadSms::extension());
        registry.extend(SmsSettings::extension());
        Sms::register_methods(registry);
        SmsComposer::register_methods(registry);
        ThreadSms::register_methods(registry);
        registry.record_observer(Arc::new(SmsQueueTrigger));
        registry.job_handler(SmsQueueJob::NAME, Arc::new(SmsQueueJob));
        registry.job_handler(SentSmsCleanup::NAME, Arc::new(SentSmsCleanup));
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/ir_cron_data.xml",
                include_str!("../data/ir_cron_data.xml"),
            ),
            ModuleDataFile::new(
                "security/sms_security.xml",
                include_str!("../security/sms_security.xml"),
            ),
            ModuleDataFile::new(
                "views/sms_composer_views.xml",
                include_str!("../views/sms_composer_views.xml"),
            ),
            ModuleDataFile::new(
                "views/sms_sms_views.xml",
                include_str!("../views/sms_sms_views.xml"),
            ),
            ModuleDataFile::new(
                "views/sms_template_views.xml",
                include_str!("../views/sms_template_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_partner_views.xml",
                include_str!("../views/res_partner_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_config_settings_views.xml",
                include_str!("../views/res_config_settings_views.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/sms.pot", include_str!("../i18n/sms.pot")),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SmsComposition::MESSAGES.to_vec();
        terms.push(SmsSendingLimit::REACHED);
        terms
    }
}
