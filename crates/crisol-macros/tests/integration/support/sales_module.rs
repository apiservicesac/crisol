use crisol_core::typed::{Many2one, One2many};
use crisol_core::{FieldValues, ModuleManifest};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, Module, OrmError, RecordSet, RegistryBuilder};
use rust_decimal::Decimal;

use super::order_amounts::{LineSubtotal, OrderTotal};

/// The sales example of the ORM tests, declared with the macros.
pub(crate) struct SalesModule;

#[model(name = "res.company", description = "Company")]
pub(crate) struct Company {
    #[field(required)]
    pub name: String,
}

#[model(name = "res.partner", description = "Contact", order = "name")]
pub(crate) struct Partner {
    #[field(required)]
    pub name: String,
    pub city: Option<String>,
    #[field(default = true)]
    pub active: bool,
    pub company_id: Option<Many2one<Company>>,
}

#[model(name = "sale.order", description = "Sales order", order = "id desc")]
pub(crate) struct SaleOrder {
    pub id: i64,
    #[field(required)]
    pub name: String,
    #[field(required)]
    pub partner_id: Many2one<Partner>,
    #[field(
        selection = [("draft", "Quotation"), ("sale", "Sales order"), ("cancel", "Cancelled")],
        default = "draft"
    )]
    pub state: String,
    #[field(inverse = "order_id")]
    pub order_line: One2many<SaleOrderLine>,
    #[field(aggregate = "sum(order_line.price_subtotal)")]
    pub amount_untaxed: Decimal,
    #[field(compute = OrderTotal, store, depends = ["amount_untaxed"])]
    pub amount_total: Decimal,
    #[field(aggregate = "count(order_line)")]
    pub line_count: i64,
}

#[model(name = "sale.order.line", description = "Sales order line")]
pub(crate) struct SaleOrderLine {
    #[field(required, on_delete = "cascade")]
    pub order_id: Many2one<SaleOrder>,
    #[field(required)]
    pub name: String,
    #[field(default = 1)]
    pub quantity: Decimal,
    #[field(default = 0)]
    pub price_unit: Decimal,
    #[field(compute = LineSubtotal, store, depends = ["quantity", "price_unit"])]
    pub price_subtotal: Decimal,
}

#[methods]
impl SaleOrder {
    /// Confirm the quotation
    #[api(write, permission = "sale.order.confirm")]
    async fn action_confirm(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        records
            .write(environment, FieldValues::new().with("state", "sale"))
            .await?;
        Ok(serde_json::json!(["sales"]))
    }

    #[api(read, description = "Count the orders")]
    pub async fn order_count(
        _environment: &mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        Ok(serde_json::json!(records.len()))
    }
}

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
