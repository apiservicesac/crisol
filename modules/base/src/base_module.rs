use crisol_hooks::{JobHandlers, Routes};
use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_jobs::{Cron, CronScheduler, CronTrigger, Job};
use crisol_loader::{
    InstalledModule, Language, ModuleCategory, ModuleDependency, ReflectedField, ReflectedModel,
    ReflectedSelection, View,
};
use crisol_macros::module;
use crisol_orm::{
    Attachment, AttachmentExtensions, ExternalIdentifierRecord, Module, ModuleMigration,
    OrmMessages, RegistryBuilder,
};
use crisol_security::{
    Capabilities, Capability, FieldPermission, Grant, Identities, PermissionGeneration,
    PermissionState, RuleExtensions, Session, SessionInfoProviders, SessionObservers,
};
use crisol_transport::ImageProcessor;

use crate::jobs::{
    AttachmentFilesCleanup, Autovacuum, CronTriggerCleanup, DeviceLogCleanup,
    ExpiredApiKeysCleanup, ExpiredSessionsCleanup, FinishedJobsCleanup, ReportBatch,
    TransientRecordsCleanup, UserLogCleanup,
};
use crate::migrations::{CreateUserSettings, MarkImportedGrants};
use crate::models::{
    AccessExplanationField, AccessExplanationLine, AccessExplanationWizard, ApiKey,
    ApiKeyDescription, ApiKeyShow, AttachmentDetails, Bank, BaseGroups, ChangePasswordWizard,
    Company, ConfigParameter, ConfigSettings, Country, CountryGroup, CountryState, CronUser,
    Currency, CurrencyRate, DecimalPrecision, DefaultValue, Device, DeviceLog,
    FieldPermissionHolder, Filter, GrantHolder, Group, GroupPrivilege, IdentityCheckWizard,
    JobUser, LanguageFormatFields, MailServer, Menu, MetadataState, ModuleButtons, ModuleUninstall,
    OwnPasswordChange, PaperFormat, Partner, PartnerBank, PartnerCategory, PartnerIndustry,
    PartnerMergeWizard, ReflectedFieldAccess, ReportAction, Sequence, SequenceDateRange,
    ServerAction, SessionUser, UrlAction, User, UserLog, UserSettings, WindowAction,
};
use crate::routes::{
    NavigationRoute, PrintJobContentRoute, PrintJobRoute, PrivilegesRoute, ReportPrintRoute,
    ReportsRoute, ServerActionsRoute,
};
use crate::services::{
    AdditionalIdentifiers, AdditionalIdentifiersCheck, AddressFormatProcessor, ApiKeyDuration,
    AttachmentDetailsExtension, AttachmentRule, BaseUrlRecorder, BranchSharedData,
    CurrentSettingsDefaults, DecimalPrecisions, DefaultValues, DeviceTracker, FieldAccessLink,
    IdentityCheck, LanguageActivation, MetadataGeneration, MetadataVersion, NewUserGroups,
    PartnerMerge, PasswordReset, RecordCreateHandler, RecordDuplicateHandler, RecordUpdateHandler,
    ReportRenderer, ServerActionHandlers, ServerActionRunner, SessionDetails, UserIdentity,
    UserSettingsCreator, VatLabelProcessor, WebhookHandler,
};

pub struct BaseModule;

#[module(manifest = "manifest.toml")]
impl Module for BaseModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        Self::register_technical_models(registry);
        Self::register_partner_models(registry);
        Self::register_access_models(registry);
        Self::register_tool_models(registry);
        Self::register_methods(registry);
        Self::register_services(registry);
        Self::register_routes(registry);
        Self::register_job_handlers(registry);
    }

    fn migrations(&self) -> Vec<Arc<dyn ModuleMigration>> {
        vec![Arc::new(CreateUserSettings), Arc::new(MarkImportedGrants)]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = WindowAction::MESSAGES.to_vec();
        terms.extend(ImageProcessor::MESSAGES);
        terms.extend(Sequence::MESSAGES);
        terms.extend(ModuleButtons::MESSAGES);
        terms.extend(IdentityCheck::MESSAGES);
        terms.extend(ApiKeyDuration::MESSAGES);
        terms.extend(ApiKeyDescription::MESSAGES);
        terms.extend(OwnPasswordChange::MESSAGES);
        terms.push(PasswordReset::NOTHING);
        terms.extend(AdditionalIdentifiers::MESSAGES);
        terms.extend(PartnerMerge::MESSAGES);
        terms.extend(User::MESSAGES);
        terms.extend(CronScheduler::MESSAGES);
        terms.extend(ServerActionRunner::MESSAGES);
        terms.extend(OrmMessages::ALL);
        terms.push(Cron::POSITIVE_INTERVAL);
        terms.push(Partner::NAME_REQUIRED);
        terms.extend(PaperFormat::MESSAGES);
        terms.extend(ReportRenderer::MESSAGES);
        terms.push(MailServer::SUCCESSFUL_TEST);
        terms
    }
}

impl BaseModule {
    fn register_technical_models(registry: &mut RegistryBuilder) {
        registry.model(InstalledModule::definition());
        registry.extend(ModuleButtons::extension());
        registry.model(ExternalIdentifierRecord::definition());
        registry.model(ReflectedModel::definition());
        registry.model(ReflectedField::definition());
        registry.model(ReflectedSelection::definition());
        registry.extend(ReflectedFieldAccess::extension());
        registry.model(DecimalPrecision::definition());
        registry.precision_provider(Arc::new(DecimalPrecisions));
        registry.model(View::definition());
        registry.model(WindowAction::definition());
        registry.model(Menu::definition());
    }

    fn register_partner_models(registry: &mut RegistryBuilder) {
        registry.model(Currency::definition());
        registry.model(CurrencyRate::definition());
        registry.model(Country::definition());
        registry.model(CountryState::definition());
        registry.model(CountryGroup::definition());
        registry.model(Language::definition());
        registry.extend(LanguageFormatFields::extension());
        registry.model(Company::definition());
        registry.model(Attachment::definition());
        registry.extend(AttachmentDetails::extension());
        registry.model(Partner::definition());
        registry.model(PartnerCategory::definition());
        registry.model(PartnerIndustry::definition());
        registry.model(Bank::definition());
        registry.model(PartnerBank::definition());
    }

    fn register_access_models(registry: &mut RegistryBuilder) {
        registry.model(ModuleCategory::definition());
        registry.model(ModuleDependency::definition());
        registry.model(GroupPrivilege::definition());
        registry.model(Group::definition());
        registry.model(User::definition());
        registry.model(UserSettings::definition());
        registry.model(UserLog::definition());
        registry.model(Device::definition());
        registry.model(DeviceLog::definition());
        registry.model(ApiKey::definition());
        registry.model(Filter::definition());
        registry.model(MetadataState::definition());
        registry.model(Grant::definition());
        registry.extend(GrantHolder::extension());
        registry.model(FieldPermission::definition());
        registry.extend(FieldPermissionHolder::extension());
        registry.model(PermissionState::definition());
        registry.model(Session::definition());
        registry.extend(SessionUser::extension());
    }

    fn register_tool_models(registry: &mut RegistryBuilder) {
        registry.model(Sequence::definition());
        registry.model(SequenceDateRange::definition());
        registry.model(ConfigParameter::definition());
        registry.model(DefaultValue::definition());
        registry.model(ConfigSettings::definition());
        registry.model(ModuleUninstall::definition());
        registry.model(IdentityCheckWizard::definition());
        registry.model(ApiKeyDescription::definition());
        registry.model(ApiKeyShow::definition());
        registry.model(OwnPasswordChange::definition());
        registry.model(ChangePasswordWizard::definition());
        registry.model(PartnerMergeWizard::definition());
        registry.model(AccessExplanationWizard::definition());
        registry.model(AccessExplanationLine::definition());
        registry.model(AccessExplanationField::definition());
        registry.model(Cron::definition());
        registry.model(CronTrigger::definition());
        registry.model(Job::definition());
        registry.extend(CronUser::extension());
        registry.extend(JobUser::extension());
        registry.model(MailServer::definition());
        registry.model(PaperFormat::definition());
        registry.model(ReportAction::definition());
        registry.model(ServerAction::definition());
        registry.model(UrlAction::definition());
    }

    fn register_methods(registry: &mut RegistryBuilder) {
        Partner::register_methods(registry);
        CurrencyRate::register_methods(registry);
        Currency::register_methods(registry);
        WindowAction::register_methods(registry);
        ConfigSettings::register_methods(registry);
        Sequence::register_methods(registry);
        Device::register_methods(registry);
        ApiKey::register_methods(registry);
        ModuleButtons::register_methods(registry);
        ModuleUninstall::register_methods(registry);
        User::register_methods(registry);
        IdentityCheckWizard::register_methods(registry);
        ApiKeyDescription::register_methods(registry);
        AccessExplanationWizard::register_methods(registry);
        OwnPasswordChange::register_methods(registry);
        ChangePasswordWizard::register_methods(registry);
        PartnerMergeWizard::register_methods(registry);
        Cron::register_methods(registry);
        Job::register_methods(registry);
        MailServer::register_methods(registry);
        PaperFormat::register_methods(registry);
        ServerAction::register_methods(registry);
    }

    fn register_services(registry: &mut RegistryBuilder) {
        PermissionGeneration::register(registry, &[Group::NAME, User::NAME]);
        registry.change_observer(Arc::new(MetadataGeneration));
        registry.change_observer(Arc::new(FieldAccessLink));
        registry.defaults_provider(Arc::new(NewUserGroups));
        registry.defaults_provider(Arc::new(DefaultValues));
        registry.defaults_provider(Arc::new(CurrentSettingsDefaults));
        registry.record_observer(Arc::new(LanguageActivation));
        registry.record_observer(Arc::new(UserSettingsCreator));
        registry.record_observer(Arc::new(AdditionalIdentifiersCheck));
        registry.record_observer(Arc::new(BranchSharedData));
        Identities::register(registry, UserIdentity);
        ServerActionHandlers::register(registry, RecordUpdateHandler);
        ServerActionHandlers::register(registry, RecordCreateHandler);
        ServerActionHandlers::register(registry, RecordDuplicateHandler);
        ServerActionHandlers::register(registry, WebhookHandler);
        Capabilities::register(
            registry,
            &[
                (Capability::SettingsAdmin, BaseGroups::SYSTEM),
                (Capability::DeveloperMode, BaseGroups::TECHNICAL_FEATURES),
            ],
        );
        RuleExtensions::register(registry, AttachmentRule);
        AttachmentExtensions::register(registry, AttachmentDetailsExtension);
        SessionObservers::register(registry, DeviceTracker);
        SessionObservers::register(registry, BaseUrlRecorder);
        SessionInfoProviders::register(registry, SessionDetails);
        SessionInfoProviders::register(registry, MetadataVersion);
        registry.view_processor(Arc::new(AddressFormatProcessor));
        registry.view_processor(Arc::new(VatLabelProcessor));
    }

    fn register_routes(registry: &mut RegistryBuilder) {
        Routes::register(registry, NavigationRoute);
        Routes::register(registry, PrivilegesRoute);
        Routes::register(registry, ReportsRoute);
        Routes::register(registry, ServerActionsRoute);
        Routes::register(registry, ReportPrintRoute);
        Routes::register(registry, PrintJobRoute);
        Routes::register(registry, PrintJobContentRoute);
    }

    fn register_job_handlers(registry: &mut RegistryBuilder) {
        JobHandlers::register(registry, Autovacuum);
        JobHandlers::register(registry, TransientRecordsCleanup);
        JobHandlers::register(registry, AttachmentFilesCleanup);
        JobHandlers::register(registry, ExpiredSessionsCleanup);
        JobHandlers::register(registry, DeviceLogCleanup);
        JobHandlers::register(registry, UserLogCleanup);
        JobHandlers::register(registry, ExpiredApiKeysCleanup);
        JobHandlers::register(registry, CronTriggerCleanup);
        JobHandlers::register(registry, FinishedJobsCleanup);
        JobHandlers::register(registry, ReportBatch);
    }
}
