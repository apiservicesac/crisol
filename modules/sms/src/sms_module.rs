use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::{SentSmsCleanup, SmsQueueJob};
use crate::models::{
    MessageSms, NotificationSms, Sms, SmsComposer, SmsSettings, SmsTemplate, ThreadSms,
};
use crate::services::{SmsComposition, SmsQueueTrigger, SmsSendingLimit};

/// Registers the SMS queue, templates and composer, the SMS messages and
/// notifications of the chatter, the gateway settings and their screens.
pub struct SmsModule;

#[module(manifest = "manifest.toml")]
impl Module for SmsModule {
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

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SmsComposition::MESSAGES.to_vec();
        terms.push(SmsSendingLimit::REACHED);
        terms
    }
}
