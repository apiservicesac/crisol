use std::sync::Arc;

use crisol_core::ModuleManifest;
use crisol_orm::{MethodDefinition, MethodExposure, Module, RegistryBuilder};

use super::PartnerReview;

/// A test module adding a method guarded by a named permission to contacts.
pub(crate) struct PartnerReviewModule;

impl PartnerReviewModule {
    pub(crate) const NAME: &'static str = "partner_review";
}

impl Module for PartnerReviewModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, "1.0.0", "Contact review").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.method(
            "res.partner",
            PartnerReview::METHOD,
            MethodDefinition::new(
                Arc::new(PartnerReview),
                MethodExposure::Write,
                "Mark the contact as reviewed",
            )
            .permission(PartnerReview::PERMISSION),
        );
    }
}
