use crisol_core::{CodeTerm, Value};
use crisol_orm::{Environment, OrmError};

use crate::UomModule;
use crate::models::Uom;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UomChain {
    pub root: i64,
    pub factor: f64,
    pub rounding: f64,
}

impl UomChain {
    pub const CYCLE: CodeTerm = CodeTerm::new(
        UomModule::NAME,
        "A unit of measure cannot be its own reference.",
        file!(),
    );
    const MAX_DEPTH: usize = 32;

    pub async fn of(environment: &mut Environment, uom_id: i64) -> Result<Self, OrmError> {
        let mut current = uom_id;
        let mut factor = 1.0;
        let mut rounding = None;
        for _ in 0..Self::MAX_DEPTH {
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .browse(Uom::NAME, vec![current])
                        .read(
                            environment,
                            &["relative_factor", "relative_uom_id", "rounding"],
                        )
                        .await
                })
                .await?;
            let Some(row) = rows.first() else {
                break;
            };
            rounding.get_or_insert(Self::number(row.get("rounding"), 0.01));
            let parent = row.get("relative_uom_id").and_then(Value::as_integer);
            match parent {
                Some(parent) if parent != current => {
                    factor *= Self::number(row.get("relative_factor"), 1.0);
                    current = parent;
                }
                _ => {
                    return Ok(Self {
                        root: current,
                        factor: factor * Self::number(row.get("relative_factor"), 1.0),
                        rounding: rounding.unwrap_or(0.01),
                    });
                }
            }
        }
        Err(environment.user_error(Self::CYCLE))
    }

    fn number(value: Option<&Value>, fallback: f64) -> f64 {
        match value {
            Some(Value::Float(number)) => *number,
            Some(Value::Integer(number)) => *number as f64,
            Some(Value::Decimal(number)) => number.to_string().parse().unwrap_or(fallback),
            _ => fallback,
        }
    }
}
