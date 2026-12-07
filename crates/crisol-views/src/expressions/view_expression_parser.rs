use super::expression_token::ExpressionToken;
use super::expression_tokenizer::ExpressionTokenizer;
use crate::{ComparisonOperator, ViewError, ViewExpression, ViewLiteral};

/// Parses the safe Python subset of Odoo 17 view attributes, with Python
/// precedence: `or` < `and` < `not` < comparisons.
pub struct ViewExpressionParser<'expression> {
    expression: &'expression str,
    tokens: Vec<ExpressionToken>,
    position: usize,
}

impl<'expression> ViewExpressionParser<'expression> {
    const KEYWORDS: [&'static str; 4] = ["and", "or", "not", "in"];

    pub fn parse(expression: &'expression str) -> Result<ViewExpression, ViewError> {
        let mut parser = Self {
            expression,
            tokens: ExpressionTokenizer::tokenize(expression)?,
            position: 0,
        };
        let parsed = parser.parse_or()?;
        match parser.peek() {
            None => Ok(parsed),
            Some(token) => Err(parser.invalid(&format!("unexpected {token:?}"))),
        }
    }

    fn parse_or(&mut self) -> Result<ViewExpression, ViewError> {
        let mut left = self.parse_and()?;
        while self.consume_keyword("or") {
            left = ViewExpression::Or(Box::new(left), Box::new(self.parse_and()?));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<ViewExpression, ViewError> {
        let mut left = self.parse_not()?;
        while self.consume_keyword("and") {
            left = ViewExpression::And(Box::new(left), Box::new(self.parse_not()?));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<ViewExpression, ViewError> {
        match self.consume_keyword("not") {
            true => Ok(ViewExpression::Not(Box::new(self.parse_not()?))),
            false => self.parse_comparison(),
        }
    }

    fn parse_comparison(&mut self) -> Result<ViewExpression, ViewError> {
        let left = self.parse_primary()?;
        let Some(operator) = self.comparison_operator() else {
            return Ok(left);
        };
        let right = self.parse_primary()?;
        if self.comparison_operator().is_some() {
            return Err(self.invalid("chained comparisons are not supported"));
        }
        Ok(ViewExpression::Comparison {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        })
    }

    fn comparison_operator(&mut self) -> Option<ComparisonOperator> {
        if let Some(ExpressionToken::Comparison(operator)) = self.peek() {
            let operator = *operator;
            self.position += 1;
            return Some(operator);
        }
        if self.consume_keyword("in") {
            return Some(ComparisonOperator::In);
        }
        let not_in =
            self.is_keyword(self.position, "not") && self.is_keyword(self.position + 1, "in");
        if not_in {
            self.position += 2;
            return Some(ComparisonOperator::NotIn);
        }
        None
    }

    fn parse_primary(&mut self) -> Result<ViewExpression, ViewError> {
        match self.peek() {
            Some(ExpressionToken::LeftParenthesis) => {
                self.position += 1;
                self.parse_parenthesized()
            }
            Some(ExpressionToken::LeftBracket) => {
                self.position += 1;
                Ok(ViewExpression::List(
                    self.parse_literals(&ExpressionToken::RightBracket)?,
                ))
            }
            Some(ExpressionToken::LeftBrace) => {
                self.position += 1;
                self.parse_dict()
            }
            Some(ExpressionToken::Identifier(name)) if !Self::is_reserved(name) => {
                let name = name.clone();
                self.position += 1;
                match self.peek() {
                    Some(ExpressionToken::LeftParenthesis) => {
                        Err(self.invalid("function calls are not supported"))
                    }
                    Some(ExpressionToken::LeftBracket) => {
                        Err(self.invalid("subscripts are not supported"))
                    }
                    _ => Ok(ViewExpression::Field(name)),
                }
            }
            _ => self.parse_literal().map(ViewExpression::Literal),
        }
    }

    /// A group `(a)`, or a tuple `()`, `('draft',)`, `('draft', 'sent')`.
    fn parse_parenthesized(&mut self) -> Result<ViewExpression, ViewError> {
        if self.consume(&ExpressionToken::RightParenthesis) {
            return Ok(ViewExpression::List(Vec::new()));
        }
        let first = self.parse_or()?;
        if !self.consume(&ExpressionToken::Comma) {
            self.expect(&ExpressionToken::RightParenthesis)?;
            return Ok(first);
        }
        let ViewExpression::Literal(first) = first else {
            return Err(self.invalid("tuple items must be literals"));
        };
        let mut items = vec![first];
        items.extend(self.parse_literals(&ExpressionToken::RightParenthesis)?);
        Ok(ViewExpression::List(items))
    }

    /// `{'key': expression, ...}` with text keys, trailing comma allowed.
    fn parse_dict(&mut self) -> Result<ViewExpression, ViewError> {
        let mut entries = Vec::new();
        while !self.consume(&ExpressionToken::RightBrace) {
            let Some(ExpressionToken::Text(key)) = self.peek().cloned() else {
                return Err(self.invalid("dict keys must be texts"));
            };
            self.position += 1;
            self.expect(&ExpressionToken::Colon)?;
            entries.push((key, self.parse_or()?));
            if !self.consume(&ExpressionToken::Comma) {
                self.expect(&ExpressionToken::RightBrace)?;
                break;
            }
        }
        Ok(ViewExpression::Dict(entries))
    }

    /// Comma separated literals up to `closing`, trailing comma allowed.
    fn parse_literals(&mut self, closing: &ExpressionToken) -> Result<Vec<ViewLiteral>, ViewError> {
        let mut items = Vec::new();
        while !self.consume(closing) {
            items.push(self.parse_literal()?);
            if !self.consume(&ExpressionToken::Comma) {
                self.expect(closing)?;
                break;
            }
        }
        Ok(items)
    }

    fn parse_literal(&mut self) -> Result<ViewLiteral, ViewError> {
        let token = self
            .peek()
            .cloned()
            .ok_or_else(|| self.invalid("unexpected end of expression"))?;
        self.position += 1;
        let literal = match token {
            ExpressionToken::Text(text) => ViewLiteral::Text(text),
            ExpressionToken::Integer(integer) => ViewLiteral::Integer(integer),
            ExpressionToken::Float(float) => ViewLiteral::Float(float),
            ExpressionToken::Minus => match self.parse_literal()? {
                ViewLiteral::Integer(integer) => ViewLiteral::Integer(-integer),
                ViewLiteral::Float(float) => ViewLiteral::Float(-float),
                _ => return Err(self.invalid("`-` is only allowed before a number")),
            },
            ExpressionToken::Identifier(name) => match name.as_str() {
                "True" => ViewLiteral::Boolean(true),
                "False" => ViewLiteral::Boolean(false),
                "None" => ViewLiteral::Null,
                _ => return Err(self.invalid(&format!("expected a literal, found `{name}`"))),
            },
            other => return Err(self.invalid(&format!("expected a literal, found {other:?}"))),
        };
        Ok(literal)
    }

    fn is_reserved(name: &str) -> bool {
        Self::KEYWORDS.contains(&name) || matches!(name, "True" | "False" | "None")
    }

    fn is_keyword(&self, position: usize, keyword: &str) -> bool {
        matches!(self.tokens.get(position), Some(ExpressionToken::Identifier(name)) if name == keyword)
    }

    fn consume_keyword(&mut self, keyword: &str) -> bool {
        let matches = self.is_keyword(self.position, keyword);
        if matches {
            self.position += 1;
        }
        matches
    }

    fn consume(&mut self, expected: &ExpressionToken) -> bool {
        let matches = self.peek() == Some(expected);
        if matches {
            self.position += 1;
        }
        matches
    }

    fn expect(&mut self, expected: &ExpressionToken) -> Result<(), ViewError> {
        match self.consume(expected) {
            true => Ok(()),
            false => Err(self.invalid(&format!("expected {expected:?}"))),
        }
    }

    fn peek(&self) -> Option<&ExpressionToken> {
        self.tokens.get(self.position)
    }

    fn invalid(&self, reason: &str) -> ViewError {
        ViewError::InvalidExpression {
            expression: self.expression.to_string(),
            reason: reason.to_string(),
        }
    }
}
