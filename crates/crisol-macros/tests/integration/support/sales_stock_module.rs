use crisol_core::{FieldValues, ModuleManifest};
use crisol_macros::{extend, methods};
use crisol_orm::{Environment, Module, NextMethod, OrmError, RecordSet, RegistryBuilder};

/// A bridge module: adds a field to `sale.order` and overrides `action_confirm`.
pub(crate) struct SalesStockModule;

#[extend(model = "sale.order")]
pub(crate) struct SaleOrderDelivery {
    #[field(
        selection = [("none", "Nothing to deliver"), ("pending", "Pending")],
        default = "none"
    )]
    pub delivery_status: String,
}

#[methods]
impl SaleOrderDelivery {
    #[override_of("action_confirm")]
    async fn action_confirm(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> Result<serde_json::Value, OrmError> {
        let mut trace = next.call(environment, records.clone(), arguments).await?;
        records
            .write(
                environment,
                FieldValues::new().with("delivery_status", "pending"),
            )
            .await?;
        if let Some(steps) = trace.as_array_mut() {
            steps.push(serde_json::json!("sales_stock"));
        }
        Ok(trace)
    }
}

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
