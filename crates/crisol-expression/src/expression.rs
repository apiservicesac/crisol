use std::fmt;
use std::sync::Arc;

use crate::{BinaryOperator, ComparisonOperator, ExpressionLiteral, UnaryOperator};

/// A parsed expression: the subset of Python that Odoo's views, templates
/// and domains use. Displayed, it is Python again, with every compound
/// operand in parentheses, so parsing the text gives the same tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(ExpressionLiteral),
    Name(String),
    List(Vec<Expression>),
    Tuple(Vec<Expression>),
    Dict(Vec<(Expression, Expression)>),
    Attribute {
        object: Box<Expression>,
        name: String,
    },
    Subscript {
        object: Box<Expression>,
        index: Box<Expression>,
    },
    Slice {
        object: Box<Expression>,
        start: Option<Box<Expression>>,
        stop: Option<Box<Expression>>,
    },
    Call {
        function: Box<Expression>,
        arguments: Vec<Expression>,
        keywords: Vec<(String, Expression)>,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },
    Binary {
        operator: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Comparison {
        first: Box<Expression>,
        rest: Vec<(ComparisonOperator, Expression)>,
    },
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
    Conditional {
        condition: Box<Expression>,
        then: Box<Expression>,
        otherwise: Box<Expression>,
    },
    Lambda {
        parameters: Vec<String>,
        body: Arc<Expression>,
    },
}

impl Expression {
    /// The dotted path of a name and its attributes (`parent.state`,
    /// `user.partner_id.id`); `None` for anything else.
    pub fn dotted_name(&self) -> Option<String> {
        match self {
            Self::Name(name) => Some(name.clone()),
            Self::Attribute { object, name } => Some(format!("{}.{name}", object.dotted_name()?)),
            _ => None,
        }
    }

    /// Whether it displays without parentheses as the operand of another
    /// expression: names, literals, displays, attributes, calls, subscripts.
    fn is_atomic(&self) -> bool {
        matches!(
            self,
            Self::Literal(_)
                | Self::Name(_)
                | Self::List(_)
                | Self::Tuple(_)
                | Self::Dict(_)
                | Self::Attribute { .. }
                | Self::Subscript { .. }
                | Self::Slice { .. }
                | Self::Call { .. }
        )
    }

    fn write_operand(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.is_atomic() {
            true => write!(formatter, "{self}"),
            false => write!(formatter, "({self})"),
        }
    }

    fn write_items(items: &[Expression], formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, item) in items.iter().enumerate() {
            if position > 0 {
                formatter.write_str(", ")?;
            }
            write!(formatter, "{item}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Expression {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Literal(literal) => write!(formatter, "{literal}"),
            Self::Name(name) => formatter.write_str(name),
            Self::List(items) => {
                formatter.write_str("[")?;
                Self::write_items(items, formatter)?;
                formatter.write_str("]")
            }
            Self::Tuple(items) => {
                formatter.write_str("(")?;
                Self::write_items(items, formatter)?;
                if items.len() == 1 {
                    formatter.write_str(",")?;
                }
                formatter.write_str(")")
            }
            Self::Dict(entries) => {
                formatter.write_str("{")?;
                for (position, (key, value)) in entries.iter().enumerate() {
                    if position > 0 {
                        formatter.write_str(", ")?;
                    }
                    write!(formatter, "{key}: {value}")?;
                }
                formatter.write_str("}")
            }
            Self::Attribute { object, name } => {
                match object.as_ref() {
                    Self::Literal(ExpressionLiteral::Integer(_) | ExpressionLiteral::Float(_)) => {
                        write!(formatter, "({object})")?;
                    }
                    _ => object.write_operand(formatter)?,
                }
                write!(formatter, ".{name}")
            }
            Self::Subscript { object, index } => {
                object.write_operand(formatter)?;
                write!(formatter, "[{index}]")
            }
            Self::Slice {
                object,
                start,
                stop,
            } => {
                object.write_operand(formatter)?;
                formatter.write_str("[")?;
                if let Some(start) = start {
                    write!(formatter, "{start}")?;
                }
                formatter.write_str(":")?;
                if let Some(stop) = stop {
                    write!(formatter, "{stop}")?;
                }
                formatter.write_str("]")
            }
            Self::Call {
                function,
                arguments,
                keywords,
            } => {
                function.write_operand(formatter)?;
                formatter.write_str("(")?;
                Self::write_items(arguments, formatter)?;
                for (position, (name, value)) in keywords.iter().enumerate() {
                    if position > 0 || !arguments.is_empty() {
                        formatter.write_str(", ")?;
                    }
                    write!(formatter, "{name}={value}")?;
                }
                formatter.write_str(")")
            }
            Self::Unary { operator, operand } => {
                formatter.write_str(operator.symbol())?;
                operand.write_operand(formatter)
            }
            Self::Binary {
                operator,
                left,
                right,
            } => {
                left.write_operand(formatter)?;
                write!(formatter, " {} ", operator.symbol())?;
                right.write_operand(formatter)
            }
            Self::Comparison { first, rest } => {
                first.write_operand(formatter)?;
                for (operator, operand) in rest {
                    write!(formatter, " {} ", operator.symbol())?;
                    operand.write_operand(formatter)?;
                }
                Ok(())
            }
            Self::And(left, right) => {
                left.write_operand(formatter)?;
                formatter.write_str(" and ")?;
                right.write_operand(formatter)
            }
            Self::Or(left, right) => {
                left.write_operand(formatter)?;
                formatter.write_str(" or ")?;
                right.write_operand(formatter)
            }
            Self::Conditional {
                condition,
                then,
                otherwise,
            } => {
                then.write_operand(formatter)?;
                formatter.write_str(" if ")?;
                condition.write_operand(formatter)?;
                formatter.write_str(" else ")?;
                otherwise.write_operand(formatter)
            }
            Self::Lambda { parameters, body } => {
                formatter.write_str("lambda")?;
                if !parameters.is_empty() {
                    write!(formatter, " {}", parameters.join(", "))?;
                }
                formatter.write_str(": ")?;
                body.write_operand(formatter)
            }
        }
    }
}
