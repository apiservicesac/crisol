use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_hooks::{JobHandlers, Routes};
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::{SentSmsCleanup, SmsQueueJob};
use crate::models::{
    MessageSms, NotificationSms, ServerActionSms, Sms, SmsComposer, SmsSettings, SmsTemplate,
    SmsTracker, ThreadSms,
};
use crate::routes::SmsStatusRoute;
use crate::services::{SmsComposition, SmsQueueTrigger, SmsSendHandler, SmsSendingLimit};
use crisol_module_base::services::ServerActionHandlers;

pub struct SmsModule;

#[module(manifest = "manifest.toml")]
impl Module for SmsModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Sms::definition());
        registry.model(SmsTracker::definition());
        registry.model(SmsTemplate::definition());
        registry.model(SmsComposer::definition());
        registry.extend(MessageSms::extension());
        registry.extend(NotificationSms::extension());
        registry.extend(ThreadSms::extension());
        registry.extend(SmsSettings::extension());
        registry.extend(ServerActionSms::extension());
        Sms::register_methods(registry);
        SmsComposer::register_methods(registry);
        ThreadSms::register_methods(registry);
        registry.record_observer(Arc::new(SmsQueueTrigger));
        Routes::register(registry, SmsStatusRoute);
        JobHandlers::register(registry, SmsQueueJob);
        JobHandlers::register(registry, SentSmsCleanup);
        ServerActionHandlers::register(registry, SmsSendHandler);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SmsComposition::MESSAGES.to_vec();
        terms.push(SmsSendingLimit::REACHED);
        terms
    }
}
