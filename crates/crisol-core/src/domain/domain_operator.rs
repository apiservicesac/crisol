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
            "=" | "==" => Self::Equal,
            "!=" | "<>" => Self::NotEqual,
            "<" => Self::Less,
            "<=" => Self::LessOrEqual,
            ">" => Self::Greater,
            ">=" => Self::GreaterOrEqual,
            "in" => Self::In,
            "not in" => Self::NotIn,
            "like" => Self::Like,
            "not like" => Self::NotLike,
            "ilike" => Self::InsensitiveLike,
            "not ilike" => Self::NotInsensitiveLike,
            "=like" => Self::RawLike,
            "=ilike" => Self::RawInsensitiveLike,
            "any" => Self::Any,
            "not any" => Self::NotAny,
            "child_of" => Self::ChildOf,
            "parent_of" => Self::ParentOf,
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
            Self::Equal => "=",
            Self::NotEqual => "!=",
            Self::Less => "<",
            Self::LessOrEqual => "<=",
            Self::Greater => ">",
            Self::GreaterOrEqual => ">=",
            Self::In => "in",
            Self::NotIn => "not in",
            Self::Like => "like",
            Self::NotLike => "not like",
            Self::InsensitiveLike => "ilike",
            Self::NotInsensitiveLike => "not ilike",
            Self::RawLike => "=like",
            Self::RawInsensitiveLike => "=ilike",
            Self::Any => "any",
            Self::NotAny => "not any",
            Self::ChildOf => "child_of",
            Self::ParentOf => "parent_of",
        }
    }
}
