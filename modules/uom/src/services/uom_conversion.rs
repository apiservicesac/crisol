use crisol_core::{CodeTerm, UserMessage};
use crisol_orm::{Environment, OrmError};

use super::UomChain;
use crate::UomModule;

pub struct UomConversion;

impl UomConversion {
    pub const NOT_POSITIVE: CodeTerm = CodeTerm::new(
        UomModule::NAME,
        "The ratio and the rounding of a unit of measure must be positive.",
        file!(),
    );
    pub const UNRELATED: CodeTerm = CodeTerm::new(
        UomModule::NAME,
        "The units «%s» and «%s» do not share a reference unit, so one cannot be converted into the other.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 3] = [Self::NOT_POSITIVE, Self::UNRELATED, UomChain::CYCLE];

    pub async fn convert(
        environment: &mut Environment,
        quantity: f64,
        from: i64,
        to: i64,
        round: bool,
    ) -> Result<f64, OrmError> {
        if from == to {
            return Ok(quantity);
        }
        let source = UomChain::of(environment, from).await?;
        let target = UomChain::of(environment, to).await?;
        if source.root != target.root {
            let names = environment
                .display_names(crate::models::Uom::NAME, &[from, to])
                .await?;
            let name = |id: i64| names.get(&id).cloned().unwrap_or_default();
            return Err(environment.user_error(
                UserMessage::new(Self::UNRELATED)
                    .argument(name(from))
                    .argument(name(to)),
            ));
        }
        let converted = quantity * source.factor / target.factor;
        Ok(if round {
            Self::round(converted, target.rounding)
        } else {
            converted
        })
    }

    pub fn round(quantity: f64, rounding: f64) -> f64 {
        if rounding <= 0.0 {
            return quantity;
        }
        let steps = quantity / rounding;
        let rounded = (steps + 1e-9_f64.copysign(steps)).round() * rounding;
        let decimals = (-rounding.log10()).ceil().max(0.0) as i32;
        let scale = 10_f64.powi(decimals);
        (rounded * scale).round() / scale
    }
}
