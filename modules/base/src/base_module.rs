use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_jobs::CronScheduler;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};
use crisol_transport::ImageProcessor;

use crate::jobs::{
    AttachmentFilesCleanup, Autovacuum, CronTriggerCleanup, DeviceLogCleanup,
    ExpiredApiKeysCleanup, ExpiredSessionsCleanup, FinishedJobsCleanup, ReportBatch,
    TransientRecordsCleanup, UserLogCleanup,
};
use crate::models::{
    AccessExplanationField, AccessExplanationLine, AccessExplanationWizard, ApiKey,
    ApiKeyDescription, ApiKeyShow, Attachment, AuditEntry, Bank, Company, ConfigParameter,
    ConfigSettings, Country, CountryGroup, CountryState, Cron, CronTrigger, Currency, CurrencyRate,
    DefaultValue, Device, DeviceLog, ExternalIdentifier, FieldPermission, Filter, Grant, Group,
    GroupPrivilege, IdentityCheckWizard, InstalledModule, Job, Language, MailServer, Menu,
    ModuleCategory, ModuleDependency, ModuleUninstall, OwnPasswordChange, PaperFormat, Partner,
    PartnerBank, PartnerCategory, PartnerIndustry, PermissionState, ReflectedField, ReflectedModel,
    ReflectedSelection, ReportAction, Sequence, SequenceDateRange, Session, User, UserLog, View,
    WindowAction,
};

use crate::services::{
    ApiKeyDuration, DefaultValues, FieldAccessLink, IdentityCheck, NewUserGroups,
    PermissionGeneration, ReportRenderer,
};

/// Registers the base models, methods, data, views, menus and translations.
pub struct BaseModule;

#[module(manifest = "manifest.toml")]
impl Module for BaseModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(InstalledModule::definition());
        registry.model(ExternalIdentifier::definition());
        registry.model(ReflectedModel::definition());
        registry.model(ReflectedField::definition());
        registry.model(ReflectedSelection::definition());
        registry.model(View::definition());
        registry.model(WindowAction::definition());
        registry.model(Menu::definition());
        registry.model(Currency::definition());
        registry.model(CurrencyRate::definition());
        registry.model(Country::definition());
        registry.model(CountryState::definition());
        registry.model(CountryGroup::definition());
        registry.model(Language::definition());
        registry.model(Company::definition());
        registry.model(Attachment::definition());
        registry.model(Partner::definition());
        registry.model(PartnerCategory::definition());
        registry.model(PartnerIndustry::definition());
        registry.model(Bank::definition());
        registry.model(PartnerBank::definition());
        registry.model(ModuleCategory::definition());
        registry.model(ModuleDependency::definition());
        registry.model(GroupPrivilege::definition());
        registry.model(Group::definition());
        registry.model(User::definition());
        registry.model(UserLog::definition());
        registry.model(Device::definition());
        registry.model(DeviceLog::definition());
        registry.model(ApiKey::definition());
        registry.model(Filter::definition());
        registry.model(Grant::definition());
        registry.model(FieldPermission::definition());
        registry.model(PermissionState::definition());
        registry.model(Session::definition());
        registry.model(Sequence::definition());
        registry.model(SequenceDateRange::definition());
        registry.model(AuditEntry::definition());
        registry.model(ConfigParameter::definition());
        registry.model(DefaultValue::definition());
        registry.model(ConfigSettings::definition());
        registry.model(ModuleUninstall::definition());
        registry.model(IdentityCheckWizard::definition());
        registry.model(ApiKeyDescription::definition());
        registry.model(ApiKeyShow::definition());
        registry.model(OwnPasswordChange::definition());
        registry.model(AccessExplanationWizard::definition());
        registry.model(AccessExplanationLine::definition());
        registry.model(AccessExplanationField::definition());
        registry.model(Cron::definition());
        registry.model(CronTrigger::definition());
        registry.model(Job::definition());
        registry.model(MailServer::definition());
        registry.model(PaperFormat::definition());
        registry.model(ReportAction::definition());
        Partner::register_methods(registry);
        CurrencyRate::register_methods(registry);
        Currency::register_methods(registry);
        WindowAction::register_methods(registry);
        ConfigSettings::register_methods(registry);
        Sequence::register_methods(registry);
        Device::register_methods(registry);
        ApiKey::register_methods(registry);
        InstalledModule::register_methods(registry);
        ModuleUninstall::register_methods(registry);
        User::register_methods(registry);
        IdentityCheckWizard::register_methods(registry);
        ApiKeyDescription::register_methods(registry);
        AccessExplanationWizard::register_methods(registry);
        OwnPasswordChange::register_methods(registry);
        Cron::register_methods(registry);
        Job::register_methods(registry);
        MailServer::register_methods(registry);
        PaperFormat::register_methods(registry);
        ReportAction::register_methods(registry);
        registry.change_observer(Arc::new(PermissionGeneration));
        registry.change_observer(Arc::new(FieldAccessLink));
        registry.defaults_provider(Arc::new(NewUserGroups));
        registry.defaults_provider(Arc::new(DefaultValues));
        registry.job_handler(Autovacuum::NAME, Arc::new(Autovacuum));
        registry.job_handler(
            TransientRecordsCleanup::NAME,
            Arc::new(TransientRecordsCleanup),
        );
        registry.job_handler(
            AttachmentFilesCleanup::NAME,
            Arc::new(AttachmentFilesCleanup),
        );
        registry.job_handler(
            ExpiredSessionsCleanup::NAME,
            Arc::new(ExpiredSessionsCleanup),
        );
        registry.job_handler(DeviceLogCleanup::NAME, Arc::new(DeviceLogCleanup));
        registry.job_handler(UserLogCleanup::NAME, Arc::new(UserLogCleanup));
        registry.job_handler(ExpiredApiKeysCleanup::NAME, Arc::new(ExpiredApiKeysCleanup));
        registry.job_handler(CronTriggerCleanup::NAME, Arc::new(CronTriggerCleanup));
        registry.job_handler(FinishedJobsCleanup::NAME, Arc::new(FinishedJobsCleanup));
        registry.job_handler(ReportBatch::NAME, Arc::new(ReportBatch));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = WindowAction::MESSAGES.to_vec();
        terms.extend(ImageProcessor::MESSAGES);
        terms.extend(Sequence::MESSAGES);
        terms.extend(InstalledModule::MESSAGES);
        terms.extend(IdentityCheck::MESSAGES);
        terms.extend(ApiKeyDuration::MESSAGES);
        terms.extend(ApiKeyDescription::MESSAGES);
        terms.extend(OwnPasswordChange::MESSAGES);
        terms.extend(User::MESSAGES);
        terms.extend(CronScheduler::MESSAGES);
        terms.extend(PaperFormat::MESSAGES);
        terms.extend(ReportRenderer::MESSAGES);
        terms.push(MailServer::SUCCESSFUL_TEST);
        terms
    }
}
