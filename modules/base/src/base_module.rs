use std::sync::Arc;

use crisol_core::{CodeTerm, ModuleManifest};
use crisol_jobs::CronScheduler;
use crisol_orm::{ImageProcessor, Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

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
    PermissionGeneration, ReportRenderer, SmtpDelivery,
};

/// Registers the base models, methods, data, views, menus and translations.
pub struct BaseModule;

impl BaseModule {
    pub const NAME: &'static str = "base";
}

impl Module for BaseModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Companies, contacts, users, access rights and system models",
        )
        .shortdesc("Base")
        .description("The kernel of Crisol, needed by every installation.")
        .author("Crisol")
        .category("Hidden/Core")
        .license("Other OSI approved licence")
        .icon("box")
        .application()
    }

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

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/res_currency_data.xml",
                include_str!("../data/res_currency_data.xml"),
            ),
            ModuleDataFile::new(
                "data/res_country_data.xml",
                include_str!("../data/res_country_data.xml"),
            ),
            ModuleDataFile::new(
                "data/res_country_state_data.xml",
                include_str!("../data/res_country_state_data.xml"),
            ),
            ModuleDataFile::new(
                "data/res_country_group_data.xml",
                include_str!("../data/res_country_group_data.xml"),
            ),
            ModuleDataFile::new(
                "data/res_lang_data.xml",
                include_str!("../data/res_lang_data.xml"),
            ),
            ModuleDataFile::new(
                "security/base_groups.xml",
                include_str!("../security/base_groups.xml"),
            ),
            ModuleDataFile::new(
                "data/report_paperformat_data.xml",
                include_str!("../data/report_paperformat_data.xml"),
            ),
            ModuleDataFile::new("data/base_data.xml", include_str!("../data/base_data.xml")),
            ModuleDataFile::new(
                "data/ir_cron_data.xml",
                include_str!("../data/ir_cron_data.xml"),
            ),
            ModuleDataFile::new(
                "data/res_partner_data.xml",
                include_str!("../data/res_partner_data.xml"),
            ),
            ModuleDataFile::new(
                "security/base_security.xml",
                include_str!("../security/base_security.xml"),
            ),
            ModuleDataFile::new(
                "views/partner_views.xml",
                include_str!("../views/partner_views.xml"),
            ),
            ModuleDataFile::new(
                "views/bank_views.xml",
                include_str!("../views/bank_views.xml"),
            ),
            ModuleDataFile::new(
                "views/localization_views.xml",
                include_str!("../views/localization_views.xml"),
            ),
            ModuleDataFile::new(
                "views/settings_views.xml",
                include_str!("../views/settings_views.xml"),
            ),
            ModuleDataFile::new(
                "views/security_views.xml",
                include_str!("../views/security_views.xml"),
            ),
            ModuleDataFile::new(
                "views/attachment_views.xml",
                include_str!("../views/attachment_views.xml"),
            ),
            ModuleDataFile::new(
                "views/device_views.xml",
                include_str!("../views/device_views.xml"),
            ),
            ModuleDataFile::new(
                "views/technical_views.xml",
                include_str!("../views/technical_views.xml"),
            ),
            ModuleDataFile::new(
                "views/ir_cron_views.xml",
                include_str!("../views/ir_cron_views.xml"),
            ),
            ModuleDataFile::new(
                "views/ir_mail_server_views.xml",
                include_str!("../views/ir_mail_server_views.xml"),
            ),
            ModuleDataFile::new(
                "views/config_parameter_views.xml",
                include_str!("../views/config_parameter_views.xml"),
            ),
            ModuleDataFile::new(
                "views/default_value_views.xml",
                include_str!("../views/default_value_views.xml"),
            ),
            ModuleDataFile::new(
                "views/ir_actions_report_views.xml",
                include_str!("../views/ir_actions_report_views.xml"),
            ),
            ModuleDataFile::new(
                "views/report_paperformat_views.xml",
                include_str!("../views/report_paperformat_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_config_settings_views.xml",
                include_str!("../views/res_config_settings_views.xml"),
            ),
            ModuleDataFile::new("data/menus.xml", include_str!("../data/menus.xml")),
        ]
    }

    fn renamed_identifiers(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "migrations/renamed_identifiers.csv",
            include_str!("../migrations/renamed_identifiers.csv"),
        )]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/es_419.po", include_str!("../i18n/es_419.po")),
            ModuleTranslationFile::new("i18n/base.pot", include_str!("../i18n/base.pot")),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = WindowAction::MESSAGES.to_vec();
        terms.extend(ImageProcessor::MESSAGES);
        terms.extend(Sequence::MESSAGES);
        terms.extend(ApiKey::MESSAGES);
        terms.extend(InstalledModule::MESSAGES);
        terms.extend(IdentityCheck::MESSAGES);
        terms.extend(ApiKeyDuration::MESSAGES);
        terms.extend(ApiKeyDescription::MESSAGES);
        terms.extend(OwnPasswordChange::MESSAGES);
        terms.extend(User::MESSAGES);
        terms.extend(CronScheduler::MESSAGES);
        terms.extend(PaperFormat::MESSAGES);
        terms.extend(ReportRenderer::MESSAGES);
        terms.push(SmtpDelivery::SUCCESSFUL_TEST);
        terms
    }
}
