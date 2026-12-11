use crisol_core::FieldValues;
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use rust_decimal::Decimal;

use super::{OrderTotal, Partner, SaleOrderLine};

/// A sales order: lines, aggregated amounts and a confirmation method.
#[model(name = "sale.order", description = "Sales order", order = "id desc")]
pub struct SaleOrder {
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

#[methods]
impl SaleOrder {
    #[api(
        write,
        permission = "sale.order.confirm",
        description = "Confirm the quotation"
    )]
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
