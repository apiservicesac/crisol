use std::sync::Arc;

use crate::{
    BinaryOperator, ComparisonOperator, Expression, ExpressionError, ExpressionLexer,
    ExpressionLiteral, ExpressionToken, UnaryOperator,
};

/// Parses the Python subset: literals, lists, tuples
/// and dicts, names, attributes, subscripts and slices, calls with keyword
/// arguments, arithmetic, comparisons, `not`/`and`/`or`, `a if c else b`
/// and `lambda`.
pub struct ExpressionParser {
    source: String,
    tokens: Vec<ExpressionToken>,
    position: usize,
}

impl ExpressionParser {
    /// Attributes such as `__class__` reach Python internals; Odoo's
    /// `safe_eval` refuses them, and so does Crisol.
    pub(crate) const PRIVATE_PREFIX: &'static str = "__";

    pub fn parse(source: &str) -> Result<Expression, ExpressionError> {
        let mut parser = Self {
            source: source.to_owned(),
            tokens: ExpressionLexer::tokenize(source)?,
            position: 0,
        };
        if parser.tokens.is_empty() {
            return Err(parser.error("the expression is empty"));
        }
        let expression = parser.expression()?;
        match parser.peek() {
            None => Ok(expression),
            Some(token) => Err(parser.error(&format!("unexpected `{}`", Self::describe(token)))),
        }
    }

    fn expression(&mut self) -> Result<Expression, ExpressionError> {
        if self.accept_keyword("lambda") {
            return self.lambda();
        }
        let value = self.or_test()?;
        if !self.accept_keyword("if") {
            return Ok(value);
        }
        let condition = self.or_test()?;
        self.expect_keyword("else")?;
        let otherwise = self.expression()?;
        Ok(Expression::Conditional {
            condition: Box::new(condition),
            then: Box::new(value),
            otherwise: Box::new(otherwise),
        })
    }

    fn lambda(&mut self) -> Result<Expression, ExpressionError> {
        let mut parameters = Vec::new();
        while !self.accept_symbol(":") {
            if !parameters.is_empty() {
                self.expect_symbol(",")?;
            }
            parameters.push(self.name()?);
        }
        let body = self.expression()?;
        Ok(Expression::Lambda {
            parameters,
            body: Arc::new(body),
        })
    }

    fn or_test(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.and_test()?;
        while self.accept_keyword("or") {
            left = Expression::Or(Box::new(left), Box::new(self.and_test()?));
        }
        Ok(left)
    }

    fn and_test(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.not_test()?;
        while self.accept_keyword("and") {
            left = Expression::And(Box::new(left), Box::new(self.not_test()?));
        }
        Ok(left)
    }

    fn not_test(&mut self) -> Result<Expression, ExpressionError> {
        if self.accept_keyword("not") {
            return Ok(Expression::Unary {
                operator: UnaryOperator::Not,
                operand: Box::new(self.not_test()?),
            });
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Result<Expression, ExpressionError> {
        let first = self.arithmetic()?;
        let mut rest = Vec::new();
        while let Some(operator) = self.comparison_operator() {
            rest.push((operator, self.arithmetic()?));
        }
        if rest.is_empty() {
            return Ok(first);
        }
        Ok(Expression::Comparison {
            first: Box::new(first),
            rest,
        })
    }

    fn comparison_operator(&mut self) -> Option<ComparisonOperator> {
        let operator = match self.peek()? {
            ExpressionToken::Symbol("==") => ComparisonOperator::Equal,
            ExpressionToken::Symbol("!=") => ComparisonOperator::NotEqual,
            ExpressionToken::Symbol("<") => ComparisonOperator::Less,
            ExpressionToken::Symbol("<=") => ComparisonOperator::LessOrEqual,
            ExpressionToken::Symbol(">") => ComparisonOperator::Greater,
            ExpressionToken::Symbol(">=") => ComparisonOperator::GreaterOrEqual,
            ExpressionToken::Name(name) if name == "in" => ComparisonOperator::In,
            ExpressionToken::Name(name) if name == "is" => {
                self.position += 1;
                return Some(if self.accept_keyword("not") {
                    ComparisonOperator::IsNot
                } else {
                    ComparisonOperator::Is
                });
            }
            ExpressionToken::Name(name)
                if name == "not"
                    && matches!(self.tokens.get(self.position + 1),
                        Some(ExpressionToken::Name(next)) if next == "in") =>
            {
                self.position += 2;
                return Some(ComparisonOperator::NotIn);
            }
            _ => return None,
        };
        self.position += 1;
        Some(operator)
    }

    fn arithmetic(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.term()?;
        loop {
            let operator = if self.accept_symbol("+") {
                BinaryOperator::Add
            } else if self.accept_symbol("-") {
                BinaryOperator::Subtract
            } else {
                return Ok(left);
            };
            left = Self::binary(operator, left, self.term()?);
        }
    }

    fn term(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.factor()?;
        loop {
            let operator = if self.accept_symbol("*") {
                BinaryOperator::Multiply
            } else if self.accept_symbol("/") {
                BinaryOperator::Divide
            } else if self.accept_symbol("//") {
                BinaryOperator::FloorDivide
            } else if self.accept_symbol("%") {
                BinaryOperator::Modulo
            } else {
                return Ok(left);
            };
            left = Self::binary(operator, left, self.factor()?);
        }
    }

    fn factor(&mut self) -> Result<Expression, ExpressionError> {
        let operator = if self.accept_symbol("-") {
            UnaryOperator::Negate
        } else if self.accept_symbol("+") {
            UnaryOperator::Plus
        } else {
            return self.power();
        };
        Ok(Expression::Unary {
            operator,
            operand: Box::new(self.factor()?),
        })
    }

    fn power(&mut self) -> Result<Expression, ExpressionError> {
        let base = self.primary()?;
        if self.accept_symbol("**") {
            return Ok(Self::binary(BinaryOperator::Power, base, self.factor()?));
        }
        Ok(base)
    }

    fn primary(&mut self) -> Result<Expression, ExpressionError> {
        let mut expression = self.atom()?;
        loop {
            if self.accept_symbol(".") {
                let name = self.name()?;
                if name.starts_with(Self::PRIVATE_PREFIX) {
                    return Err(
                        self.error(&format!("the private attribute `{name}` is not allowed"))
                    );
                }
                expression = Expression::Attribute {
                    object: Box::new(expression),
                    name,
                };
            } else if self.accept_symbol("(") {
                expression = self.call(expression)?;
            } else if self.accept_symbol("[") {
                expression = self.subscript(expression)?;
            } else {
                return Ok(expression);
            }
        }
    }

    fn call(&mut self, function: Expression) -> Result<Expression, ExpressionError> {
        let mut arguments = Vec::new();
        let mut keywords = Vec::new();
        while !self.accept_symbol(")") {
            if !arguments.is_empty() || !keywords.is_empty() {
                self.expect_symbol(",")?;
                if self.accept_symbol(")") {
                    break;
                }
            }
            let is_keyword = matches!(self.peek(), Some(ExpressionToken::Name(_)))
                && matches!(
                    self.tokens.get(self.position + 1),
                    Some(ExpressionToken::Symbol("="))
                );
            if is_keyword {
                let name = self.name()?;
                self.expect_symbol("=")?;
                keywords.push((name, self.expression()?));
            } else if keywords.is_empty() {
                arguments.push(self.expression()?);
            } else {
                return Err(self.error("positional argument after a keyword argument"));
            }
        }
        Ok(Expression::Call {
            function: Box::new(function),
            arguments,
            keywords,
        })
    }

    fn subscript(&mut self, object: Expression) -> Result<Expression, ExpressionError> {
        let start = match self.peek() {
            Some(ExpressionToken::Symbol(":")) => None,
            _ => Some(Box::new(self.expression()?)),
        };
        if !self.accept_symbol(":") {
            self.expect_symbol("]")?;
            let index = start.ok_or_else(|| self.error("empty subscript"))?;
            return Ok(Expression::Subscript {
                object: Box::new(object),
                index,
            });
        }
        let stop = match self.peek() {
            Some(ExpressionToken::Symbol("]")) => None,
            _ => Some(Box::new(self.expression()?)),
        };
        self.expect_symbol("]")?;
        Ok(Expression::Slice {
            object: Box::new(object),
            start,
            stop,
        })
    }

    fn atom(&mut self) -> Result<Expression, ExpressionError> {
        let token = self
            .next()
            .ok_or_else(|| self.error("unexpected end of the expression"))?;
        match token {
            ExpressionToken::Integer(number) => {
                Ok(Expression::Literal(ExpressionLiteral::Integer(number)))
            }
            ExpressionToken::Float(number) => {
                Ok(Expression::Literal(ExpressionLiteral::Float(number)))
            }
            ExpressionToken::Text(mut text) => {
                while let Some(ExpressionToken::Text(next)) = self.peek() {
                    text.push_str(next);
                    self.position += 1;
                }
                Ok(Expression::Literal(ExpressionLiteral::Text(text)))
            }
            ExpressionToken::Name(name) => match name.as_str() {
                "True" => Ok(Expression::Literal(ExpressionLiteral::Boolean(true))),
                "False" => Ok(Expression::Literal(ExpressionLiteral::Boolean(false))),
                "None" => Ok(Expression::Literal(ExpressionLiteral::None)),
                "and" | "or" | "not" | "in" | "is" | "if" | "else" | "lambda" | "for" => {
                    Err(self.error(&format!("unexpected `{name}`")))
                }
                _ => Ok(Expression::Name(name)),
            },
            ExpressionToken::Symbol("(") => self.parenthesized(),
            ExpressionToken::Symbol("[") => {
                let items = self.items("]")?;
                Ok(Expression::List(items))
            }
            ExpressionToken::Symbol("{") => self.dict(),
            ExpressionToken::Symbol(symbol) => Err(self.error(&format!("unexpected `{symbol}`"))),
        }
    }

    fn parenthesized(&mut self) -> Result<Expression, ExpressionError> {
        if self.accept_symbol(")") {
            return Ok(Expression::Tuple(Vec::new()));
        }
        let first = self.expression()?;
        if self.accept_symbol(")") {
            return Ok(first);
        }
        self.expect_symbol(",")?;
        let mut items = vec![first];
        items.extend(self.items(")")?);
        Ok(Expression::Tuple(items))
    }

    /// Comma-separated expressions up to `closing`, a trailing comma allowed.
    fn items(&mut self, closing: &'static str) -> Result<Vec<Expression>, ExpressionError> {
        let mut items = Vec::new();
        while !self.accept_symbol(closing) {
            if !items.is_empty() {
                self.expect_symbol(",")?;
                if self.accept_symbol(closing) {
                    break;
                }
            }
            items.push(self.expression()?);
            if matches!(self.peek(), Some(ExpressionToken::Name(name)) if name == "for") {
                return Err(self.error("comprehensions are not supported"));
            }
        }
        Ok(items)
    }

    fn dict(&mut self) -> Result<Expression, ExpressionError> {
        let mut entries = Vec::new();
        while !self.accept_symbol("}") {
            if !entries.is_empty() {
                self.expect_symbol(",")?;
                if self.accept_symbol("}") {
                    break;
                }
            }
            let key = self.expression()?;
            self.expect_symbol(":")?;
            entries.push((key, self.expression()?));
        }
        Ok(Expression::Dict(entries))
    }

    fn binary(operator: BinaryOperator, left: Expression, right: Expression) -> Expression {
        Expression::Binary {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    fn name(&mut self) -> Result<String, ExpressionError> {
        match self.next() {
            Some(ExpressionToken::Name(name)) => Ok(name),
            Some(token) => Err(self.error(&format!(
                "expected a name, found `{}`",
                Self::describe(&token)
            ))),
            None => Err(self.error("expected a name")),
        }
    }

    fn peek(&self) -> Option<&ExpressionToken> {
        self.tokens.get(self.position)
    }

    fn next(&mut self) -> Option<ExpressionToken> {
        let token = self.tokens.get(self.position).cloned();
        self.position += 1;
        token
    }

    fn accept_symbol(&mut self, symbol: &str) -> bool {
        let found = matches!(self.peek(), Some(ExpressionToken::Symbol(found)) if *found == symbol);
        if found {
            self.position += 1;
        }
        found
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), ExpressionError> {
        if self.accept_symbol(symbol) {
            return Ok(());
        }
        let found = self
            .peek()
            .map_or_else(|| "the end".to_owned(), Self::describe);
        Err(self.error(&format!("expected `{symbol}`, found `{found}`")))
    }

    fn accept_keyword(&mut self, keyword: &str) -> bool {
        let found = matches!(self.peek(), Some(ExpressionToken::Name(name)) if name == keyword);
        if found {
            self.position += 1;
        }
        found
    }

    fn expect_keyword(&mut self, keyword: &str) -> Result<(), ExpressionError> {
        if self.accept_keyword(keyword) {
            return Ok(());
        }
        Err(self.error(&format!("expected `{keyword}`")))
    }

    fn describe(token: &ExpressionToken) -> String {
        match token {
            ExpressionToken::Name(name) => name.clone(),
            ExpressionToken::Integer(number) => number.to_string(),
            ExpressionToken::Float(number) => number.to_string(),
            ExpressionToken::Text(text) => format!("'{text}'"),
            ExpressionToken::Symbol(symbol) => (*symbol).to_owned(),
        }
    }

    fn error(&self, reason: &str) -> ExpressionError {
        ExpressionError::syntax(&self.source, reason)
    }
}
