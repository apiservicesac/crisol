use serde_json::Value as Json;

use super::{Domain, DomainCondition, DomainOperator};
use crate::CrisolError;

pub struct DomainParser;

impl DomainParser {
    pub fn parse(domain: &Json) -> Result<Domain, CrisolError> {
        let items = domain
            .as_array()
            .ok_or_else(|| CrisolError::InvalidDomain("a domain must be a list".into()))?;
        let mut position = 0;
        let mut terms = Vec::new();
        while position < items.len() {
            terms.push(Self::parse_term(items, &mut position)?);
        }
        Ok(match terms.len() {
            0 => Domain::True,
            1 => terms.remove(0),
            _ => Domain::And(terms),
        })
    }

    pub fn parse_text(domain: &str) -> Result<Domain, CrisolError> {
        let json: Json = serde_json::from_str(domain)
            .map_err(|error| CrisolError::InvalidDomain(format!("invalid JSON: {error}")))?;
        Self::parse(&json)
    }

    fn parse_term(items: &[Json], position: &mut usize) -> Result<Domain, CrisolError> {
        let item = items
            .get(*position)
            .ok_or_else(|| CrisolError::InvalidDomain("missing operand after operator".into()))?;
        *position += 1;
        match item {
            Json::String(symbol) if symbol == "&" => {
                let left = Self::parse_term(items, position)?;
                let right = Self::parse_term(items, position)?;
                Ok(Domain::And(vec![left, right]))
            }
            Json::String(symbol) if symbol == "|" => {
                let left = Self::parse_term(items, position)?;
                let right = Self::parse_term(items, position)?;
                Ok(Domain::Or(vec![left, right]))
            }
            Json::String(symbol) if symbol == "!" => {
                Ok(Domain::Not(Box::new(Self::parse_term(items, position)?)))
            }
            Json::Array(leaf) => Self::parse_leaf(leaf),
            other => Err(CrisolError::InvalidDomain(format!(
                "unexpected domain item {other}"
            ))),
        }
    }

    fn parse_leaf(leaf: &[Json]) -> Result<Domain, CrisolError> {
        match leaf {
            [
                Json::Number(left),
                Json::String(operator),
                Json::Number(right),
            ] if operator == "=" && right.as_i64() == Some(1) => match left.as_i64() {
                Some(1) => Ok(Domain::True),
                Some(0) => Ok(Domain::False),
                _ => Err(CrisolError::InvalidDomain(format!(
                    "invalid constant leaf {leaf:?}"
                ))),
            },
            [Json::String(path), Json::String(operator), value] => {
                let operator = DomainOperator::parse(operator)?;
                Ok(Domain::Condition(DomainCondition::new(
                    path,
                    operator,
                    value.clone(),
                )))
            }
            _ => Err(CrisolError::InvalidDomain(format!(
                "a condition must be [field, operator, value], got {leaf:?}"
            ))),
        }
    }
}
