use crisol_core::CodeTerm;
use crisol_hooks::{JobHandlers, Routes};
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::DigestSendJob;
use crate::models::{Digest, DigestSettings, DigestTip};
use crate::routes::DigestUnsubscribeRoute;
use crate::services::{DigestKpis, DigestSender, MessagesSentKpi, UsersConnectedKpi};

pub struct DigestModule;

#[module(manifest = "manifest.toml")]
impl Module for DigestModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Digest::definition());
        registry.model(DigestTip::definition());
        registry.extend(DigestSettings::extension());
        Digest::register_methods(registry);
        DigestKpis::register(registry, UsersConnectedKpi);
        DigestKpis::register(registry, MessagesSentKpi);
        JobHandlers::register(registry, DigestSendJob);
        Routes::register(registry, DigestUnsubscribeRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        vec![
            DigestKpis::LAST_DAY,
            DigestKpis::LAST_WEEK,
            DigestKpis::LAST_MONTH,
            UsersConnectedKpi::LABEL,
            MessagesSentKpi::LABEL,
            DigestSender::DELIVERY_FAILED,
        ]
    }
}
