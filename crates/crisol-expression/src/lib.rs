//! The safe subset of Python that Odoo writes in views, QWeb templates and
//! record rule domains: one lexer, one parser and one syntax tree. Each user
//! keeps its own reading of the tree: views compile it for the web client,
//! QWeb evaluates it and the loader translates Odoo's domains.

mod binary_operator;
mod comparison_operator;
mod expression;
pub mod expression_error;
mod expression_lexer;
mod expression_literal;
mod expression_parser;
mod expression_token;
mod unary_operator;

pub use binary_operator::BinaryOperator;
pub use comparison_operator::ComparisonOperator;
pub use expression::Expression;
pub use expression_error::ExpressionError;
use expression_lexer::ExpressionLexer;
pub use expression_literal::ExpressionLiteral;
pub use expression_parser::ExpressionParser;
use expression_token::ExpressionToken;
pub use unary_operator::UnaryOperator;
