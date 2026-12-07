use super::xpath_axis::XPathAxis;
use super::xpath_condition::XPathCondition;
use super::xpath_predicate::XPathPredicate;
use super::xpath_step::XPathStep;
use crate::{ViewError, XPathExpression};

/// Recursive-descent parser for [`XPathExpression`].
pub(crate) struct XPathParser<'source> {
    source: &'source str,
    characters: Vec<char>,
    position: usize,
}

impl<'source> XPathParser<'source> {
    pub(crate) fn new(source: &'source str) -> Self {
        Self {
            source,
            characters: source.chars().collect(),
            position: 0,
        }
    }

    pub(crate) fn parse(mut self) -> Result<XPathExpression, ViewError> {
        self.skip_whitespace();
        let leading_axis = self.parse_separator();
        let mut axis = leading_axis.unwrap_or(XPathAxis::Child);
        let mut steps = Vec::new();
        loop {
            steps.push(self.parse_step(axis)?);
            match self.parse_separator() {
                Some(next_axis) => axis = next_axis,
                None => break,
            }
        }
        self.skip_whitespace();
        if self.position < self.characters.len() {
            return Err(self.unsupported("unexpected character"));
        }
        if leading_axis.is_some() && steps[0].axis == XPathAxis::SelfNode {
            return Err(self.unsupported("`.` cannot follow `/`"));
        }
        Ok(XPathExpression::new(leading_axis.is_some(), steps))
    }

    fn parse_separator(&mut self) -> Option<XPathAxis> {
        if self.consume("//") {
            Some(XPathAxis::Descendant)
        } else if self.consume("/") {
            Some(XPathAxis::Child)
        } else {
            None
        }
    }

    fn parse_step(&mut self, axis: XPathAxis) -> Result<XPathStep, ViewError> {
        if self.consume("..") {
            return Err(self.unsupported("the parent step `..` is not supported"));
        }
        if self.consume(".") {
            if axis == XPathAxis::Descendant || self.peek() == Some('[') {
                return Err(self.unsupported("`.` only supports the plain form"));
            }
            return Ok(XPathStep {
                axis: XPathAxis::SelfNode,
                tag_name: None,
                predicates: Vec::new(),
            });
        }
        let tag_name = match self.consume("*") {
            true => None,
            false => Some(self.parse_name()?),
        };
        if self.peek() == Some('(') {
            return Err(self.unsupported("node functions are not supported"));
        }
        let mut predicates = Vec::new();
        while self.consume("[") {
            predicates.push(self.parse_predicate()?);
            self.skip_whitespace();
            self.expect("]")?;
        }
        Ok(XPathStep {
            axis,
            tag_name,
            predicates,
        })
    }

    fn parse_predicate(&mut self) -> Result<XPathPredicate, ViewError> {
        self.skip_whitespace();
        if self
            .peek()
            .is_some_and(|character| character.is_ascii_digit())
        {
            let digits = self.take_while(|character| character.is_ascii_digit());
            return match digits.parse::<usize>() {
                Ok(position) if position > 0 => Ok(XPathPredicate::Position(position)),
                _ => Err(self.unsupported("positions start at 1")),
            };
        }
        let mut conditions = vec![self.parse_condition()?];
        while self.consume_keyword("and") {
            conditions.push(self.parse_condition()?);
        }
        Ok(XPathPredicate::Conditions(conditions))
    }

    fn parse_condition(&mut self) -> Result<XPathCondition, ViewError> {
        self.skip_whitespace();
        if self.consume("@") {
            let name = self.parse_name()?;
            self.skip_whitespace();
            if !self.consume("=") {
                return Ok(XPathCondition::AttributeExists(name));
            }
            self.skip_whitespace();
            let value = self.parse_quoted()?;
            return Ok(XPathCondition::AttributeEquals { name, value });
        }
        if self.consume("hasclass(") {
            let mut classes = Vec::new();
            loop {
                self.skip_whitespace();
                classes.push(self.parse_quoted()?);
                self.skip_whitespace();
                if !self.consume(",") {
                    break;
                }
            }
            self.expect(")")?;
            return Ok(XPathCondition::HasClass(classes));
        }
        Err(self.unsupported(
            "predicates support `@attribute`, `@attribute='value'`, `hasclass()` and positions",
        ))
    }

    fn parse_name(&mut self) -> Result<String, ViewError> {
        if !self
            .peek()
            .is_some_and(|character| character.is_alphabetic() || character == '_')
        {
            return Err(self.unsupported("expected a name"));
        }
        Ok(self.take_while(|character| {
            character.is_alphanumeric() || character == '_' || character == '-'
        }))
    }

    fn parse_quoted(&mut self) -> Result<String, ViewError> {
        let quote = match self.peek() {
            Some(quote @ ('\'' | '"')) => quote,
            _ => return Err(self.unsupported("expected a quoted string")),
        };
        self.position += 1;
        let value = self.take_while(|character| character != quote);
        if !self.consume(&quote.to_string()) {
            return Err(self.unsupported("unterminated string"));
        }
        Ok(value)
    }

    fn consume_keyword(&mut self, keyword: &str) -> bool {
        let start = self.position;
        self.skip_whitespace();
        let followed_by_boundary = self
            .characters
            .get(self.position + keyword.chars().count())
            .is_some_and(|character| character.is_whitespace() || *character == '@');
        if followed_by_boundary && self.consume(keyword) {
            return true;
        }
        self.position = start;
        false
    }

    fn expect(&mut self, token: &str) -> Result<(), ViewError> {
        match self.consume(token) {
            true => Ok(()),
            false => Err(self.unsupported(&format!("expected `{token}`"))),
        }
    }

    fn consume(&mut self, token: &str) -> bool {
        let token: Vec<char> = token.chars().collect();
        let matches = self.characters[self.position..].starts_with(&token);
        if matches {
            self.position += token.len();
        }
        matches
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> String {
        let start = self.position;
        while self.peek().is_some_and(&accept) {
            self.position += 1;
        }
        self.characters[start..self.position].iter().collect()
    }

    fn skip_whitespace(&mut self) {
        self.take_while(char::is_whitespace);
    }

    fn peek(&self) -> Option<char> {
        self.characters.get(self.position).copied()
    }

    fn unsupported(&self, reason: &str) -> ViewError {
        ViewError::UnsupportedXPath {
            expression: self.source.to_string(),
            reason: format!("{reason} at offset {}", self.position),
        }
    }
}
