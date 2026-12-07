use crisol_core::typed::Many2one;
use crisol_macros::model;
use rust_decimal::Decimal;

use super::{LineSubtotal, SaleOrder};

/// A line of a sales order, with its computed subtotal.
#[model(name = "sale.order.line", description = "Sales order line")]
pub struct SaleOrderLine {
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
