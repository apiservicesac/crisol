use std::sync::Arc;

use crisol_core::{CodeTerm, ModelExtension};
use crisol_hooks::JobHandlers;
use crisol_macros::module;
use crisol_module_base::models::Partner;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::{FetchmailJob, MailQueueJob, ScheduledMessagesJob};
use crate::models::{
    Activity, ActivityMixin, ActivityPlan, ActivityPlanTemplate, ActivitySchedule, ActivityType,
    Alias, AliasDomain, Blacklist, BlacklistRemove, ComposeMessage, FetchmailServer, Follower,
    Mail, MailTemplate, MailThread, Message, MessageSubtype, Notification, ScheduledMessage,
    ServerActionMail, ThreadBlacklist, TrackingValue, UserNotificationPreference,
};
use crate::services::{
    ActivityCompletion, ActivityObserver, ActivityPlans, ActivityScheduleHandler, BlacklistEntries,
    BlacklistNormalizer, ComposerSending, FetchmailServers, FollowersAddHandler,
    FollowersRemoveHandler, MailBusNotifications, MailPostHandler, MailQueueTrigger,
    TemplateContextualAction, TemplateSaving, ThreadObserver,
};
use crisol_module_base::services::ServerActionHandlers;

pub struct MailModule;

impl MailModule {
    fn partner_extension() -> ModelExtension {
        ModelExtension::new(Partner::NAME)
            .inherit(MailThread::NAME)
            .inherit(ActivityMixin::NAME)
            .inherit(ThreadBlacklist::NAME)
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
        registry.model(ActivityPlan::definition());
        registry.model(ActivityPlanTemplate::definition());
        ActivityPlan::register_methods(registry);
        registry.model(ActivitySchedule::definition());
        registry.model(Mail::definition());
        registry.model(AliasDomain::definition());
        registry.model(Alias::definition());
        registry.model(FetchmailServer::definition());
        registry.model(ScheduledMessage::definition());
        registry.model(MailTemplate::definition());
        registry.model(ComposeMessage::definition());
        registry.model(MailThread::definition());
        registry.model(ActivityMixin::definition());
        registry.model(ThreadBlacklist::definition());
        registry.model(Blacklist::definition());
        registry.model(BlacklistRemove::definition());
        registry.extend(
            ModelExtension::new(Blacklist::NAME)
                .tracking("email", 1)
                .tracking("active", 2),
        );
        registry.extend(Self::partner_extension());
        registry.extend(UserNotificationPreference::extension());
        registry.extend(ServerActionMail::extension());
        MailThread::register_methods(registry);
        ActivityMixin::register_methods(registry);
        Activity::register_methods(registry);
        ActivitySchedule::register_methods(registry);
        Notification::register_methods(registry);
        Mail::register_methods(registry);
        Alias::register_methods(registry);
        FetchmailServer::register_methods(registry);
        ScheduledMessage::register_methods(registry);
        MailTemplate::register_methods(registry);
        ComposeMessage::register_methods(registry);
        ThreadBlacklist::register_methods(registry);
        Blacklist::register_methods(registry);
        BlacklistRemove::register_methods(registry);
        registry.record_observer(Arc::new(ThreadObserver));
        registry.record_observer(Arc::new(ActivityObserver));
        registry.record_observer(Arc::new(MailQueueTrigger));
        registry.record_observer(Arc::new(MailBusNotifications));
        registry.record_observer(Arc::new(BlacklistNormalizer));
        JobHandlers::register(registry, MailQueueJob);
        JobHandlers::register(registry, FetchmailJob);
        JobHandlers::register(registry, ScheduledMessagesJob);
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
        terms.extend(BlacklistEntries::MESSAGES);
        terms.extend(FetchmailServers::MESSAGES);
        terms.extend(ActivityPlans::MESSAGES);
        terms.push(ActivitySchedule::NO_TYPE);
        terms
    }
}
