use super::AggregateFunction;

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateDefinition {
    pub function: AggregateFunction,
    pub relation_field: String,
    pub target_field: Option<String>,
}

impl AggregateDefinition {
    pub fn sum(relation_field: &str, target_field: &str) -> Self {
        Self::of(AggregateFunction::Sum, relation_field, Some(target_field))
    }

    pub fn count(relation_field: &str) -> Self {
        Self::of(AggregateFunction::Count, relation_field, None)
    }

    pub fn of(
        function: AggregateFunction,
        relation_field: &str,
        target_field: Option<&str>,
    ) -> Self {
        Self {
            function,
            relation_field: relation_field.to_owned(),
            target_field: target_field.map(str::to_owned),
        }
    }
}
