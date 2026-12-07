use std::sync::Arc;

use crisol_core::{BoxFuture, FieldDefinition, FieldValues, ModelExtension, ModuleManifest};
use crisol_orm::{
    Environment, MethodHandler, Module, NextMethod, OrmError, RecordSet, RegistryBuilder,
};

/// A bridge module: adds a field to `sale.order` and overrides `action_confirm`.
pub(crate) struct SalesStockModule;

pub(super) struct ConfirmOrderWithDelivery;

impl MethodHandler for ConfirmOrderWithDelivery {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let mut trace = next.call(environment, records.clone(), arguments).await?;
            records
                .write(
                    environment,
                    FieldValues::new().with("delivery_status", "pending"),
                )
                .await?;
            trace
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!("sales_stock"));
            Ok(trace)
        })
    }
}

impl Module for SalesStockModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales_stock", "1.0.0", "Test bridge")
            .depends(&["sales"])
            .auto_install()
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(
            ModelExtension::new("sale.order").field(
                FieldDefinition::selection(
                    "delivery_status",
                    &[("none", "Nothing to deliver"), ("pending", "Pending")],
                )
                .default("none"),
            ),
        );
        registry.override_method(
            "sale.order",
            "action_confirm",
            Arc::new(ConfirmOrderWithDelivery),
        );
    }
}
