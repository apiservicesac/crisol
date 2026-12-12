use std::fmt;

use super::{NullsPosition, OrderDirection};
use crate::CrisolError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderTerm {
    pub field_name: String,
    pub direction: OrderDirection,
    pub nulls: Option<NullsPosition>,
}

impl OrderTerm {
    pub fn new(field_name: &str, direction: OrderDirection) -> Self {
        Self {
            field_name: field_name.to_owned(),
            direction,
            nulls: None,
        }
    }

    pub fn nulls(mut self, position: NullsPosition) -> Self {
        self.nulls = Some(position);
        self
    }

    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (field_name, direction, nulls) = match words.as_slice() {
            [field_name] => (field_name, None, None),
            [field_name, direction] => (field_name, Some(direction), None),
            [field_name, keyword, position] if keyword.eq_ignore_ascii_case("nulls") => {
                (field_name, None, Some(position))
            }
            [field_name, direction, keyword, position] if keyword.eq_ignore_ascii_case("nulls") => {
                (field_name, Some(direction), Some(position))
            }
            _ => {
                return Err(CrisolError::InvalidOrder(format!(
                    "`{text}` must be a field, its direction and where its empty values go"
                )));
            }
        };
        Ok(Self {
            field_name: (*field_name).to_owned(),
            direction: direction
                .map(|direction| OrderDirection::parse(direction))
                .transpose()?
                .unwrap_or_default(),
            nulls: nulls
                .map(|position| NullsPosition::parse(position))
                .transpose()?,
        })
    }
}

impl fmt::Display for OrderTerm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.field_name)?;
        if self.direction == OrderDirection::Descending {
            write!(formatter, " {}", self.direction.keyword())?;
        }
        match self.nulls {
            Some(position) => write!(formatter, " {}", position.keyword()),
            None => Ok(()),
        }
    }
}
