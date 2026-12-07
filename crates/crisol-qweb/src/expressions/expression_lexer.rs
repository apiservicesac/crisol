use crate::{ExpressionToken, QwebError};

/// Splits a Python expression into tokens.
pub(crate) struct ExpressionLexer;

impl ExpressionLexer {
    /// Longest first, so `**` wins over `*`.
    const SYMBOLS: [&'static str; 23] = [
        "**", "//", "==", "!=", "<=", ">=", "(", ")", "[", "]", "{", "}", ",", ":", ".", "+", "-",
        "*", "/", "%", "<", ">", "=",
    ];

    pub(crate) fn tokenize(source: &str) -> Result<Vec<ExpressionToken>, QwebError> {
        let characters: Vec<char> = source.chars().collect();
        let mut tokens = Vec::new();
        let mut position = 0;
        while position < characters.len() {
            let character = characters[position];
            if character.is_whitespace() {
                position += 1;
            } else if character.is_ascii_digit()
                || (character == '.'
                    && characters
                        .get(position + 1)
                        .is_some_and(char::is_ascii_digit))
            {
                position = Self::number(source, &characters, position, &mut tokens)?;
            } else if character == '\'' || character == '"' {
                position = Self::text(source, &characters, position, &mut tokens)?;
            } else if character.is_alphabetic() || character == '_' {
                let start = position;
                while position < characters.len()
                    && (characters[position].is_alphanumeric() || characters[position] == '_')
                {
                    position += 1;
                }
                let name: String = characters[start..position].iter().collect();
                if matches!(characters.get(position), Some('\'' | '"'))
                    && matches!(name.as_str(), "f" | "F" | "b" | "B" | "r" | "R" | "u" | "U")
                {
                    return Err(Self::error(source, "string prefixes are not supported"));
                }
                tokens.push(ExpressionToken::Name(name));
            } else {
                let rest: String = characters[position..].iter().take(2).collect();
                let symbol = Self::SYMBOLS
                    .iter()
                    .find(|symbol| rest.starts_with(**symbol))
                    .ok_or_else(|| {
                        Self::error(source, &format!("unexpected character `{character}`"))
                    })?;
                tokens.push(ExpressionToken::Symbol(symbol));
                position += symbol.chars().count();
            }
        }
        Ok(tokens)
    }

    fn number(
        source: &str,
        characters: &[char],
        start: usize,
        tokens: &mut Vec<ExpressionToken>,
    ) -> Result<usize, QwebError> {
        let mut position = start;
        let mut is_float = false;
        while position < characters.len() {
            let character = characters[position];
            if character.is_ascii_digit() || character == '_' {
                position += 1;
            } else if character == '.' && !is_float {
                is_float = true;
                position += 1;
            } else if matches!(character, 'e' | 'E') {
                is_float = true;
                position += 1;
                if matches!(characters.get(position), Some('+' | '-')) {
                    position += 1;
                }
            } else {
                break;
            }
        }
        let text: String = characters[start..position]
            .iter()
            .filter(|character| **character != '_')
            .collect();
        let token = if is_float {
            text.parse()
                .map(ExpressionToken::Float)
                .map_err(|_| Self::error(source, &format!("invalid number `{text}`")))?
        } else {
            text.parse()
                .map(ExpressionToken::Integer)
                .map_err(|_| Self::error(source, &format!("invalid number `{text}`")))?
        };
        tokens.push(token);
        Ok(position)
    }

    fn text(
        source: &str,
        characters: &[char],
        start: usize,
        tokens: &mut Vec<ExpressionToken>,
    ) -> Result<usize, QwebError> {
        let quote = characters[start];
        let mut position = start + 1;
        let mut text = String::new();
        loop {
            let Some(&character) = characters.get(position) else {
                return Err(Self::error(source, "unterminated string"));
            };
            position += 1;
            match character {
                character if character == quote => break,
                '\\' => {
                    let Some(&escaped) = characters.get(position) else {
                        return Err(Self::error(source, "unterminated string"));
                    };
                    position += 1;
                    match escaped {
                        'n' => text.push('\n'),
                        't' => text.push('\t'),
                        'r' => text.push('\r'),
                        '0' => text.push('\0'),
                        '\\' | '\'' | '"' => text.push(escaped),
                        other => {
                            text.push('\\');
                            text.push(other);
                        }
                    }
                }
                other => text.push(other),
            }
        }
        tokens.push(ExpressionToken::Text(text));
        Ok(position)
    }

    fn error(source: &str, reason: &str) -> QwebError {
        QwebError::Syntax {
            expression: source.to_owned(),
            reason: reason.to_owned(),
        }
    }
}
