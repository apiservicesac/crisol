use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{
    AnalyticAccount, AnalyticApplicability, AnalyticLine, AnalyticMixin, AnalyticPlan,
    DistributionModel,
};
use crate::services::{DistributionCheck, PlanHierarchy};

pub struct AnalyticModule;

#[module(manifest = "manifest.toml")]
impl Module for AnalyticModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(AnalyticPlan::definition());
        registry.model(AnalyticApplicability::definition());
        registry.model(AnalyticAccount::definition());
        registry.model(AnalyticLine::definition());
        registry.model(AnalyticMixin::definition());
        registry.model(DistributionModel::definition());
        AnalyticPlan::register_methods(registry);
        AnalyticAccount::register_methods(registry);
        DistributionModel::register_methods(registry);
        registry.record_observer(Arc::new(PlanHierarchy));
        registry.record_observer(Arc::new(DistributionCheck));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        vec![
            DistributionCheck::MALFORMED,
            DistributionCheck::UNKNOWN_ACCOUNT,
            DistributionCheck::MANDATORY_PLAN,
        ]
    }
}
