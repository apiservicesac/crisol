use std::sync::Arc;

use crisol_core::{
    AggregateDefinition, BoxFuture, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest,
    OnDelete,
};
use crisol_orm::{
    Environment, MethodDefinition, MethodExposure, MethodHandler, Module, NextMethod, OrmError,
    RecordSet, RegistryBuilder,
};

use super::order_amounts::{LineSubtotal, OrderTotal};

/// A small sales module used by the tests: company, partner, order, lines.
pub(crate) struct SalesModule;

pub(super) struct ConfirmOrder;

impl MethodHandler for ConfirmOrder {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            records
                .write(environment, FieldValues::new().with("state", "sale"))
                .await?;
            Ok(serde_json::json!(["sales"]))
        })
    }
}

impl Module for SalesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales", "1.0.0", "Test sales")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("res.company", "Company")
                .field(FieldDefinition::char("name").required()),
        );
        registry.model(
            ModelDefinition::new("res.partner", "Contact")
                .order("name")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::char("city"))
                .field(FieldDefinition::boolean("active").default(true))
                .field(FieldDefinition::many2one("company_id", "res.company")),
        );
        registry.model(
            ModelDefinition::new("sale.order", "Sales order")
                .order("id desc")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::many2one("partner_id", "res.partner").required())
                .field(
                    FieldDefinition::selection(
                        "state",
                        &[
                            ("draft", "Quotation"),
                            ("sale", "Sales order"),
                            ("cancel", "Cancelled"),
                        ],
                    )
                    .default("draft"),
                )
                .field(FieldDefinition::one2many(
                    "order_line",
                    "sale.order.line",
                    "order_id",
                ))
                .field(
                    FieldDefinition::monetary("amount_untaxed")
                        .aggregate(AggregateDefinition::sum("order_line", "price_subtotal")),
                )
                .field(
                    FieldDefinition::monetary("amount_total")
                        .computed(&["amount_untaxed"], Arc::new(OrderTotal))
                        .store(),
                )
                .field(
                    FieldDefinition::integer("line_count")
                        .aggregate(AggregateDefinition::count("order_line")),
                ),
        );
        registry.model(
            ModelDefinition::new("sale.order.line", "Sales order line")
                .field(
                    FieldDefinition::many2one("order_id", "sale.order")
                        .required()
                        .on_delete(OnDelete::Cascade),
                )
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::monetary("quantity").default(rust_decimal::Decimal::ONE))
                .field(FieldDefinition::monetary("price_unit").default(rust_decimal::Decimal::ZERO))
                .field(
                    FieldDefinition::monetary("price_subtotal")
                        .computed(&["quantity", "price_unit"], Arc::new(LineSubtotal))
                        .store(),
                ),
        );
        registry.method(
            "sale.order",
            "action_confirm",
            MethodDefinition::new(
                Arc::new(ConfirmOrder),
                MethodExposure::Write,
                "Confirm the quotation",
            ),
        );
    }
}
