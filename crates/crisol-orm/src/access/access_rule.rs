use super::Operation;
use crate::sql::SqlFragment;

#[derive(Debug, Clone)]
pub struct AccessRule {
    pub model: String,
    pub operation: Operation,
    pub allowed: bool,
    pub predicate: Option<SqlFragment>,
}

impl AccessRule {
    pub fn unrestricted(model: &str, operation: &Operation) -> Self {
        Self {
            model: model.to_owned(),
            operation: operation.clone(),
            allowed: true,
            predicate: None,
        }
    }

    pub fn denied(model: &str, operation: &Operation) -> Self {
        Self {
            allowed: false,
            predicate: Some(SqlFragment::constant(false)),
            ..Self::unrestricted(model, operation)
        }
    }

    pub fn record_predicate(&self) -> Option<&SqlFragment> {
        self.predicate
            .as_ref()
            .filter(|predicate| !predicate.is_true())
    }
}
