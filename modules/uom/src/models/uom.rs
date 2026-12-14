use crisol_core::typed::{Many2one, One2many};
use crisol_core::{FieldValues, UserMessage, Value};
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::{UomChain, UomConversion};

#[model(
    name = "uom.uom",
    description = "Product Unit of Measure",
    order = "sequence, id"
)]
pub struct Uom {
    pub id: i64,
    #[field(string = "Unit Name", required, translate)]
    pub name: String,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Contains",
        help = "How much bigger or smaller this unit is compared to the reference UoM for this unit",
        digits = (16, 6),
        default = 1.0,
        required
    )]
    pub relative_factor: f64,
    #[field(
        string = "Rounding Precision",
        help = "The computed quantity will be a multiple of this value. Use 1.0 for a Unit of Measure that cannot be further split, such as a piece.",
        digits = (12, 6),
        default = 0.01,
        required
    )]
    pub rounding: f64,
    #[field(
        string = "Active",
        help = "Uncheck the active field to disable a unit of measure without deleting it.",
        default = true
    )]
    pub active: bool,
    #[field(string = "Reference Unit", index, on_delete = "cascade")]
    pub relative_uom_id: Option<Many2one<Self>>,
    #[field(string = "Related UoMs", inverse = "relative_uom_id")]
    pub related_uom_ids: One2many<Self>,
    #[field(
        string = "Ratio",
        help = "How many times this unit holds the reference unit at the root of its chain",
        compute = "compute_factor",
        store,
        depends = ["relative_factor", "relative_uom_id"]
    )]
    pub factor: f64,
}

#[methods]
impl Uom {
    #[constraint(fields = ["relative_factor", "rounding"])]
    fn check_factors(records: &[FieldValues]) -> Result<(), UserMessage> {
        for record in records {
            let positive = |field: &str| match record.get(field) {
                Some(Value::Float(number)) => *number > 0.0,
                _ => true,
            };
            if !positive("relative_factor") || !positive("rounding") {
                return Err(UserMessage::new(UomConversion::NOT_POSITIVE));
            }
        }
        Ok(())
    }

    #[api(private)]
    async fn compute_factor(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut factors = Vec::new();
        for record in ComputeArguments::records(&arguments) {
            let own = record
                .get("relative_factor")
                .and_then(Json::as_f64)
                .unwrap_or(1.0);
            let parent = record.get("relative_uom_id").and_then(Json::as_i64);
            let chained = match parent {
                Some(parent) => UomChain::of(environment, parent).await?.factor,
                None => 1.0,
            };
            factors.push(json!(own * chained));
        }
        Ok(Json::Array(factors))
    }

    #[api(
        read,
        description = "Convert a quantity from these units to another unit of the same reference"
    )]
    async fn compute_quantity(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let from = records.ids().first().copied().unwrap_or_default();
        let to = arguments
            .get("to_unit")
            .and_then(Json::as_i64)
            .unwrap_or(from);
        let quantity = arguments
            .get("quantity")
            .and_then(Json::as_f64)
            .unwrap_or_default();
        let round = arguments
            .get("round")
            .and_then(Json::as_bool)
            .unwrap_or(true);
        Ok(json!(
            UomConversion::convert(environment, quantity, from, to, round).await?
        ))
    }
}
