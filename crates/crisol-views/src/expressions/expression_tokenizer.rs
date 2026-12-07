use super::expression_token::ExpressionToken;
use crate::{ComparisonOperator, ViewError};

/// Splits a view expression into [`ExpressionToken`]s, rejecting any
/// character outside the supported subset.
pub(crate) struct ExpressionTokenizer<'expression> {
    expression: &'expression str,
    characters: Vec<char>,
    position: usize,
}

impl<'expression> ExpressionTokenizer<'expression> {
    pub(crate) fn tokenize(
        expression: &'expression str,
    ) -> Result<Vec<ExpressionToken>, ViewError> {
        let mut tokenizer = Self {
            expression,
            characters: expression.chars().collect(),
            position: 0,
        };
        let mut tokens = Vec::new();
        while let Some(character) = tokenizer.peek() {
            if character.is_whitespace() {
                tokenizer.position += 1;
                continue;
            }
            tokens.push(tokenizer.next_token(character)?);
        }
        Ok(tokens)
    }

    fn next_token(&mut self, character: char) -> Result<ExpressionToken, ViewError> {
        if character.is_ascii_digit() {
            return self.number();
        }
        if character.is_alphabetic() || character == '_' {
            return self.identifier();
        }
        self.position += 1;
        let token = match character {
            '\'' | '"' => return self.text(character),
            '(' => ExpressionToken::LeftParenthesis,
            ')' => ExpressionToken::RightParenthesis,
            '[' => ExpressionToken::LeftBracket,
            ']' => ExpressionToken::RightBracket,
            '{' => ExpressionToken::LeftBrace,
            '}' => ExpressionToken::RightBrace,
            ':' => ExpressionToken::Colon,
            ',' => ExpressionToken::Comma,
            '-' => ExpressionToken::Minus,
            '=' if self.consume('=') => ExpressionToken::Comparison(ComparisonOperator::Equal),
            '!' if self.consume('=') => ExpressionToken::Comparison(ComparisonOperator::NotEqual),
            '<' if self.consume('=') => {
                ExpressionToken::Comparison(ComparisonOperator::LessOrEqual)
            }
            '>' if self.consume('=') => {
                ExpressionToken::Comparison(ComparisonOperator::GreaterOrEqual)
            }
            '<' => ExpressionToken::Comparison(ComparisonOperator::Less),
            '>' => ExpressionToken::Comparison(ComparisonOperator::Greater),
            '.' => return Err(self.invalid("attribute access is only allowed on field names")),
            '+' | '*' | '/' | '%' | '@' | '&' | '|' | '^' | '~' => {
                return Err(self.invalid("arithmetic and bitwise operators are not supported"));
            }
            other => return Err(self.invalid(&format!("unexpected character `{other}`"))),
        };
        Ok(token)
    }

    fn number(&mut self) -> Result<ExpressionToken, ViewError> {
        let literal = self.take_while(|character| character.is_ascii_digit() || character == '.');
        if self
            .peek()
            .is_some_and(|character| character.is_alphanumeric() || character == '_')
        {
            return Err(self.invalid("malformed number"));
        }
        let token = match literal.contains('.') {
            true => literal
                .parse::<f64>()
                .ok()
                .filter(|float| float.is_finite())
                .map(ExpressionToken::Float),
            false => literal.parse::<i64>().ok().map(ExpressionToken::Integer),
        };
        token.ok_or_else(|| self.invalid(&format!("malformed number `{literal}`")))
    }

    fn identifier(&mut self) -> Result<ExpressionToken, ViewError> {
        let identifier = self.take_while(|character| {
            character.is_alphanumeric() || character == '_' || character == '.'
        });
        if identifier.split('.').any(str::is_empty) {
            return Err(self.invalid(&format!("malformed name `{identifier}`")));
        }
        Ok(ExpressionToken::Identifier(identifier))
    }

    fn text(&mut self, quote: char) -> Result<ExpressionToken, ViewError> {
        let mut text = String::new();
        loop {
            let character = self
                .peek()
                .ok_or_else(|| self.invalid("unterminated string"))?;
            self.position += 1;
            match character {
                _ if character == quote => break,
                '\\' => {
                    let escaped = self
                        .peek()
                        .ok_or_else(|| self.invalid("unterminated string"))?;
                    self.position += 1;
                    text.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        other => other,
                    });
                }
                other => text.push(other),
            }
        }
        Ok(ExpressionToken::Text(text))
    }

    fn consume(&mut self, expected: char) -> bool {
        let matches = self.peek() == Some(expected);
        if matches {
            self.position += 1;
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

    fn peek(&self) -> Option<char> {
        self.characters.get(self.position).copied()
    }

    fn invalid(&self, reason: &str) -> ViewError {
        ViewError::InvalidExpression {
            expression: self.expression.to_string(),
            reason: reason.to_string(),
        }
    }
}
