use std::sync::Arc;

use crisol_core::{
    AggregateDefinition, FieldDefinition, ModelDefinition, ModuleManifest, OnDelete,
};
use crisol_orm::{Module, RegistryBuilder};

use super::line_subtotal::LineSubtotal;

/// Orders and lines with computed subtotals and aggregated totals, the
/// shape of the sales workload, for `crisol bench`.
pub(crate) struct BenchModule;

impl BenchModule {
    pub(crate) const NAME: &'static str = "bench";
}

impl Module for BenchModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, "0.1.0", "Benchmark models").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("bench.order", "Benchmark order")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::many2one("partner_id", "res.partner").required())
                .field(FieldDefinition::one2many(
                    "line_ids",
                    "bench.order.line",
                    "order_id",
                ))
                .field(
                    FieldDefinition::monetary("amount_total")
                        .aggregate(AggregateDefinition::sum("line_ids", "price_subtotal")),
                )
                .field(
                    FieldDefinition::integer("line_count")
                        .aggregate(AggregateDefinition::count("line_ids")),
                ),
        );
        registry.model(
            ModelDefinition::new("bench.order.line", "Benchmark order line")
                .field(
                    FieldDefinition::many2one("order_id", "bench.order")
                        .required()
                        .on_delete(OnDelete::Cascade),
                )
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::monetary("quantity"))
                .field(FieldDefinition::monetary("price_unit"))
                .field(
                    FieldDefinition::monetary("price_subtotal")
                        .computed(&["quantity", "price_unit"], Arc::new(LineSubtotal))
                        .store(),
                ),
        );
    }
}
