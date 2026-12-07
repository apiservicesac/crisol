use crisol_core::FieldValues;
use crisol_macros::{extend, methods};
use crisol_orm::{Environment, NextMethod, OrmError, RecordSet};

/// The bridge's extension of `sale.order`: a delivery status, and
/// `action_confirm` overridden to set it.
#[extend(model = "sale.order")]
pub struct SaleOrderDelivery {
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
