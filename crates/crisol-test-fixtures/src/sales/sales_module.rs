use crisol_core::ModuleManifest;
use crisol_orm::{Module, RegistryBuilder};

use super::{Company, Partner, SaleOrder, SaleOrderLine};

/// The sales example the ORM and macro tests share: company, partner,
/// order and lines, declared with the macros.
pub struct SalesModule;

impl Module for SalesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales", "1.0.0", "Test sales")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Company::definition());
        registry.model(Partner::definition());
        registry.model(SaleOrder::definition());
        registry.model(SaleOrderLine::definition());
        SaleOrder::register_methods(registry);
    }
}
