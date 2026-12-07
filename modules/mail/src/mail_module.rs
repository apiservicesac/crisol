use std::sync::Arc;

use crisol_core::{CodeTerm, ModelExtension};
use crisol_macros::module;
use crisol_module_base::models::Partner;
use crisol_orm::{Module, RegistryBuilder};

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
    /// Contacts get the chatter and activities, and log changes of their
    /// name, email, phone, company and tax ID as in Odoo (Crisol has no salesperson yet).
    fn partner_extension() -> ModelExtension {
        ModelExtension::new(Partner::NAME)
            .inherit(MailThread::NAME)
            .inherit(ActivityMixin::NAME)
            .tracking("name", 1)
            .tracking("email", 1)
            .tracking("phone", 2)
            .tracking("parent_id", 3)
            .tracking("vat", 5)
    }
}

#[module(manifest = "manifest.toml")]
impl Module for MailModule {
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

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = vec![ThreadObserver::CREATED, ActivityObserver::ASSIGNED];
        terms.extend(ActivityCompletion::MESSAGES);
        terms
    }
}
