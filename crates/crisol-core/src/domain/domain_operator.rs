use crate::CrisolError;

/// Operators accepted in a domain condition (Odoo compatible subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainOperator {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    In,
    NotIn,
    Like,
    NotLike,
    InsensitiveLike,
    NotInsensitiveLike,
    RawLike,
    RawInsensitiveLike,
    /// `('order_line', 'any', [domain])` on relational fields.
    Any,
    NotAny,
    /// `('id', 'child_of', ids)`: the records and all their descendants.
    ChildOf,
    /// `('id', 'parent_of', ids)`: the records and all their ancestors.
    ParentOf,
}

impl DomainOperator {
    pub fn parse(symbol: &str) -> Result<Self, CrisolError> {
        Ok(match symbol {
            "=" | "==" => DomainOperator::Equal,
            "!=" | "<>" => DomainOperator::NotEqual,
            "<" => DomainOperator::Less,
            "<=" => DomainOperator::LessOrEqual,
            ">" => DomainOperator::Greater,
            ">=" => DomainOperator::GreaterOrEqual,
            "in" => DomainOperator::In,
            "not in" => DomainOperator::NotIn,
            "like" => DomainOperator::Like,
            "not like" => DomainOperator::NotLike,
            "ilike" => DomainOperator::InsensitiveLike,
            "not ilike" => DomainOperator::NotInsensitiveLike,
            "=like" => DomainOperator::RawLike,
            "=ilike" => DomainOperator::RawInsensitiveLike,
            "any" => DomainOperator::Any,
            "not any" => DomainOperator::NotAny,
            "child_of" => DomainOperator::ChildOf,
            "parent_of" => DomainOperator::ParentOf,
            other => {
                return Err(CrisolError::InvalidDomain(format!(
                    "unsupported operator `{other}`"
                )));
            }
        })
    }

    /// The operator as written in a domain.
    pub fn symbol(self) -> &'static str {
        match self {
            DomainOperator::Equal => "=",
            DomainOperator::NotEqual => "!=",
            DomainOperator::Less => "<",
            DomainOperator::LessOrEqual => "<=",
            DomainOperator::Greater => ">",
            DomainOperator::GreaterOrEqual => ">=",
            DomainOperator::In => "in",
            DomainOperator::NotIn => "not in",
            DomainOperator::Like => "like",
            DomainOperator::NotLike => "not like",
            DomainOperator::InsensitiveLike => "ilike",
            DomainOperator::NotInsensitiveLike => "not ilike",
            DomainOperator::RawLike => "=like",
            DomainOperator::RawInsensitiveLike => "=ilike",
            DomainOperator::Any => "any",
            DomainOperator::NotAny => "not any",
            DomainOperator::ChildOf => "child_of",
            DomainOperator::ParentOf => "parent_of",
        }
    }
}
