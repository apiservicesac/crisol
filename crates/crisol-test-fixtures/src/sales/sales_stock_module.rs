use crisol_core::ModuleManifest;
use crisol_orm::{Module, RegistryBuilder};

use super::SaleOrderDelivery;

/// A bridge module: adds a field to `sale.order` and overrides `action_confirm`.
pub struct SalesStockModule;

impl Module for SalesStockModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales_stock", "1.0.0", "Test bridge")
            .depends(&["sales"])
            .auto_install()
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(SaleOrderDelivery::extension());
        SaleOrderDelivery::register_methods(registry);
    }
}
