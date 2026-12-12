use std::fmt;

use super::{OrderDirection, OrderTerm};
use crate::CrisolError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Order {
    terms: Vec<OrderTerm>,
}

impl Order {
    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        let terms = text
            .split(',')
            .map(str::trim)
            .filter(|term| !term.is_empty())
            .map(OrderTerm::parse)
            .collect::<Result<_, _>>()?;
        Ok(Self { terms })
    }

    pub fn by(field_name: &str) -> Self {
        Self::default().then_by(field_name)
    }

    pub fn by_descending(field_name: &str) -> Self {
        Self::default().then_by_descending(field_name)
    }

    pub fn then_by(self, field_name: &str) -> Self {
        self.then(OrderTerm::new(field_name, OrderDirection::Ascending))
    }

    pub fn then_by_descending(self, field_name: &str) -> Self {
        self.then(OrderTerm::new(field_name, OrderDirection::Descending))
    }

    pub fn then(mut self, term: OrderTerm) -> Self {
        self.terms.push(term);
        self
    }

    pub fn terms(&self) -> &[OrderTerm] {
        &self.terms
    }

    pub fn sorts_by(&self, field_name: &str) -> bool {
        self.terms.iter().any(|term| term.field_name == field_name)
    }
}

impl fmt::Display for Order {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, term) in self.terms.iter().enumerate() {
            if position > 0 {
                formatter.write_str(", ")?;
            }
            write!(formatter, "{term}")?;
        }
        Ok(())
    }
}
