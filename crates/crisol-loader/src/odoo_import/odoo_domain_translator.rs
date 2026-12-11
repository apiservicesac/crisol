use crisol_expression::{Expression, ExpressionLiteral, ExpressionParser, UnaryOperator};
use serde_json::{Value as Json, json};

use crate::OdooDomain;

/// Translates the Python domains of Odoo record rules (`domain_force`,
/// `ir.access.domain`) into Crisol JSON domains. The text is parsed by
/// `crisol-expression`; literals, nested lists and tuples, the `&`, `|`
/// and `!` operators and the usual context names (`user.id`,
/// `company_ids`, `user.partner_id.id`...) are understood; anything else
/// (function calls, other attributes) is refused with the reason, so the
/// importer can leave the rule inactive.
pub struct OdooDomainTranslator;

impl OdooDomainTranslator {
    /// Odoo names, as Python writes them back, and the placeholder each becomes.
    pub(crate) const CONTEXT_NAMES: [(&'static str, &'static str); 12] = [
        ("user.id", "${user_id}"),
        ("uid", "${user_id}"),
        ("user.partner_id.id", "${partner_id}"),
        ("user.partner_id", "${partner_id}"),
        ("company_id", "${company_id}"),
        ("user.company_id.id", "${company_id}"),
        ("company_ids", "${company_ids}"),
        ("user.company_ids.ids", "${company_ids}"),
        ("user.groups_id.ids", "${group_ids}"),
        ("user.group_ids.ids", "${group_ids}"),
        ("user.all_group_ids.ids", "${group_ids}"),
        ("time.strftime('%Y-%m-%d')", "${today}"),
    ];
    pub(crate) const ACCESS_OPERATOR: &'static str = "access";

    pub fn translate(source: &str) -> Result<OdooDomain, String> {
        if source.trim().is_empty() {
            return Ok(OdooDomain::Records(None));
        }
        let parsed = ExpressionParser::parse(source.trim()).map_err(|error| error.to_string())?;
        let Json::Array(items) = Self::value(&parsed)? else {
            return Err(format!("`{source}` is not a list"));
        };
        if let [Json::Array(condition)] = items.as_slice()
            && condition.get(1).and_then(Json::as_str) == Some(Self::ACCESS_OPERATOR)
        {
            return condition
                .first()
                .and_then(Json::as_str)
                .map(|field| OdooDomain::Related(field.to_owned()))
                .ok_or_else(|| format!("invalid access condition in `{source}`"));
        }
        if items.iter().any(|item| {
            item.as_array().is_some_and(|condition| {
                condition.get(1).and_then(Json::as_str) == Some(Self::ACCESS_OPERATOR)
            })
        }) {
            return Err(format!(
                "the access operator is only supported alone, in `{source}`"
            ));
        }
        if items.is_empty() || items == [json!([1, "=", 1])] {
            return Ok(OdooDomain::Records(None));
        }
        Ok(OdooDomain::Records(Some(Json::Array(items).to_string())))
    }

    /// The JSON of a literal, a list or tuple, or a context name.
    fn value(expression: &Expression) -> Result<Json, String> {
        match expression {
            Expression::List(items) | Expression::Tuple(items) => items
                .iter()
                .map(Self::value)
                .collect::<Result<_, _>>()
                .map(Json::Array),
            Expression::Literal(literal) => Ok(Self::literal(literal)),
            Expression::Unary {
                operator: UnaryOperator::Negate,
                operand,
            } => match operand.as_ref() {
                Expression::Literal(ExpressionLiteral::Integer(number)) => Ok(Json::from(-number)),
                Expression::Literal(ExpressionLiteral::Float(number)) => Ok(Json::from(-number)),
                _ => Self::context_name(expression),
            },
            other => Self::context_name(other),
        }
    }

    /// Odoo's `None` and `False` both become `false`, as in its domains.
    fn literal(literal: &ExpressionLiteral) -> Json {
        match literal {
            ExpressionLiteral::None | ExpressionLiteral::Boolean(false) => Json::Bool(false),
            ExpressionLiteral::Boolean(true) => Json::Bool(true),
            ExpressionLiteral::Integer(number) => Json::from(*number),
            ExpressionLiteral::Float(number) => Json::from(*number),
            ExpressionLiteral::Text(text) => Json::String(text.clone()),
        }
    }

    fn context_name(expression: &Expression) -> Result<Json, String> {
        let name = expression.to_string();
        Self::CONTEXT_NAMES
            .iter()
            .find(|(odoo, _)| *odoo == name)
            .map(|(_, placeholder)| Json::String((*placeholder).to_owned()))
            .ok_or_else(|| format!("`{name}` cannot be translated"))
    }
}
