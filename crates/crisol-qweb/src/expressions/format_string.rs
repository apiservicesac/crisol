use crate::{FormatPart, QwebError};
use crisol_expression::{ExpressionError, ExpressionParser};

/// A string with `{{ expression }}` or `#{ expression }` insertions, as
/// `t-attf-*`, `t-valuef` and dynamic `t-call` names write them.
#[derive(Debug, Clone, PartialEq)]
pub struct FormatString {
    pub parts: Vec<FormatPart>,
}

impl FormatString {
    const OPENINGS: [&'static str; 2] = ["{{", "#{"];

    pub fn parse(source: &str) -> Result<Self, QwebError> {
        let mut parts = Vec::new();
        let mut rest = source;
        while let Some((start, opening)) = Self::OPENINGS
            .iter()
            .filter_map(|opening| rest.find(opening).map(|start| (start, *opening)))
            .min_by_key(|(start, _)| *start)
        {
            if start > 0 {
                parts.push(FormatPart::Literal(rest[..start].to_owned()));
            }
            let closing = if opening == "{{" { "}}" } else { "}" };
            let after = &rest[start + opening.len()..];
            let end = after.find(closing).ok_or_else(|| {
                ExpressionError::syntax(source, &format!("`{opening}` is not closed"))
            })?;
            parts.push(FormatPart::Expression(ExpressionParser::parse(
                after[..end].trim(),
            )?));
            rest = &after[end + closing.len()..];
        }
        if !rest.is_empty() {
            parts.push(FormatPart::Literal(rest.to_owned()));
        }
        Ok(Self { parts })
    }
}
