use crate::{
    ExpressionEvaluator, ExpressionParser, InlinePart, QwebContext, QwebError, QwebScope,
    ValueDisplay,
};

/// Odoo's `inline_template` engine, for one-line texts such as an email's
/// subject and recipients: `{{ expression }}` inserts a value as plain text,
/// `{{ expression || default }}` gives a default when it is `None` or `False`.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineTemplate {
    pub parts: Vec<InlinePart>,
}

impl InlineTemplate {
    const OPEN: &'static str = "{{";
    const CLOSE: &'static str = "}}";
    const DEFAULT_SEPARATOR: &'static str = "||";

    pub fn parse(source: &str) -> Result<Self, QwebError> {
        let mut parts = Vec::new();
        let mut rest = source;
        while let Some(start) = rest.find(Self::OPEN) {
            if start > 0 {
                parts.push(InlinePart::Literal(rest[..start].to_owned()));
            }
            let after = &rest[start + Self::OPEN.len()..];
            let end = after.find(Self::CLOSE).ok_or_else(|| QwebError::Syntax {
                expression: source.to_owned(),
                reason: "`{{` is not closed".to_owned(),
            })?;
            let (expression, default) = Self::split_default(after[..end].trim());
            parts.push(InlinePart::Expression {
                expression: ExpressionParser::parse(expression)?,
                default,
            });
            rest = &after[end + Self::CLOSE.len()..];
        }
        if !rest.is_empty() {
            parts.push(InlinePart::Literal(rest.to_owned()));
        }
        Ok(Self { parts })
    }

    pub async fn render(
        &self,
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<String, QwebError> {
        let mut text = String::new();
        for part in &self.parts {
            match part {
                InlinePart::Literal(literal) => text.push_str(literal),
                InlinePart::Expression {
                    expression,
                    default,
                } => {
                    let value =
                        ExpressionEvaluator::evaluate(expression, scope, &mut *context).await?;
                    match value.is_none_or_false() {
                        true => text.push_str(default),
                        false => text.push_str(&ValueDisplay::text(&value)),
                    }
                }
            }
        }
        Ok(text)
    }

    /// `expression || default`, the default unquoted; `||` inside quotes is text.
    fn split_default(inner: &str) -> (&str, String) {
        let mut quote = None;
        for (position, character) in inner.char_indices() {
            match (quote, character) {
                (None, '\'' | '"') => quote = Some(character),
                (Some(open), character) if character == open => quote = None,
                (None, '|') if inner[position..].starts_with(Self::DEFAULT_SEPARATOR) => {
                    let default = inner[position + Self::DEFAULT_SEPARATOR.len()..].trim();
                    let unquoted = default
                        .strip_prefix('\'')
                        .and_then(|text| text.strip_suffix('\''))
                        .or_else(|| {
                            default
                                .strip_prefix('"')
                                .and_then(|text| text.strip_suffix('"'))
                        })
                        .unwrap_or(default);
                    return (inner[..position].trim(), unquoted.to_owned());
                }
                _ => {}
            }
        }
        (inner, String::new())
    }
}
