use std::fmt;

/// A constant written in an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionLiteral {
    /// Python `None`.
    None,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Text(String),
}

impl fmt::Display for ExpressionLiteral {
    /// The literal as Python writes it; texts in single quotes.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => formatter.write_str("None"),
            Self::Boolean(true) => formatter.write_str("True"),
            Self::Boolean(false) => formatter.write_str("False"),
            Self::Integer(number) => write!(formatter, "{number}"),
            Self::Float(number) => write!(formatter, "{number:?}"),
            Self::Text(text) => {
                formatter.write_str("'")?;
                for character in text.chars() {
                    match character {
                        '\\' => formatter.write_str("\\\\")?,
                        '\'' => formatter.write_str("\\'")?,
                        '\n' => formatter.write_str("\\n")?,
                        '\t' => formatter.write_str("\\t")?,
                        '\r' => formatter.write_str("\\r")?,
                        '\0' => formatter.write_str("\\0")?,
                        other => write!(formatter, "{other}")?,
                    }
                }
                formatter.write_str("'")
            }
        }
    }
}
