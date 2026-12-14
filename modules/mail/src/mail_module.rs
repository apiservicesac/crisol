use std::sync::Arc;

use crisol_core::{CodeTerm, ModelExtension};
use crisol_hooks::JobHandlers;
use crisol_macros::module;
use crisol_module_base::models::Partner;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::MailQueueJob;
use crate::models::{
    Activity, ActivityMixin, ActivityType, ComposeMessage, Follower, Mail, MailTemplate,
    MailThread, Message, MessageSubtype, Notification, ServerActionMail, TrackingValue,
    UserNotificationPreference,
};
use crate::services::{
    ActivityCompletion, ActivityObserver, ActivityScheduleHandler, ComposerSending,
    FollowersAddHandler, FollowersRemoveHandler, MailPostHandler, MailQueueTrigger,
    TemplateContextualAction, TemplateSaving, ThreadObserver,
};
use crisol_module_base::services::ServerActionHandlers;

pub struct MailModule;

impl MailModule {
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
        registry.model(ComposeMessage::definition());
        registry.model(MailThread::definition());
        registry.model(ActivityMixin::definition());
        registry.extend(Self::partner_extension());
        registry.extend(UserNotificationPreference::extension());
        registry.extend(ServerActionMail::extension());
        MailThread::register_methods(registry);
        ActivityMixin::register_methods(registry);
        Activity::register_methods(registry);
        Notification::register_methods(registry);
        Mail::register_methods(registry);
        MailTemplate::register_methods(registry);
        ComposeMessage::register_methods(registry);
        registry.record_observer(Arc::new(ThreadObserver));
        registry.record_observer(Arc::new(ActivityObserver));
        registry.record_observer(Arc::new(MailQueueTrigger));
        JobHandlers::register(registry, MailQueueJob);
        ServerActionHandlers::register(registry, MailPostHandler);
        ServerActionHandlers::register(registry, FollowersAddHandler);
        ServerActionHandlers::register(registry, FollowersRemoveHandler);
        ServerActionHandlers::register(registry, ActivityScheduleHandler);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = vec![ThreadObserver::CREATED, ActivityObserver::ASSIGNED];
        terms.extend(ActivityCompletion::MESSAGES);
        terms.extend(ComposerSending::MESSAGES);
        terms.push(TemplateSaving::NO_SUBJECT);
        terms.push(TemplateContextualAction::NO_MODEL);
        terms
    }
}
