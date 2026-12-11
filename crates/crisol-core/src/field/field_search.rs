use crate::{CrisolError, Domain, DomainOperator};

pub trait FieldSearch: Send + Sync {
    fn search(
        &self,
        operator: DomainOperator,
        value: &serde_json::Value,
    ) -> Result<Domain, CrisolError>;
}
