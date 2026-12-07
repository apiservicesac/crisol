//! A QWeb template engine compatible with Odoo 20: Python-like expressions,
//! the `t-*` directives, escaping with Markup, `t-call` with its content as
//! `0`, and Odoo's `inline_template` for one-line texts. Records, fields and
//! templates are reached through a `QwebContext`; the engine knows nothing
//! of the database, so reports, emails and later the portal share it.

mod expressions;
pub mod qweb_error;
mod rendering;
mod templates;
mod values;

pub use expressions::{
    BinaryOperator, BuiltinFunction, ComparisonOperator, Expression, ExpressionEvaluator,
    ExpressionParser, FormatPart, FormatString, QwebLambda, UnaryOperator,
};
use expressions::{ExpressionLexer, ExpressionToken};
pub use qweb_error::QwebError;
use rendering::TextFormatter;
pub use rendering::{HtmlEscaper, QwebContext, QwebRenderer, QwebScope};
pub use templates::{
    AttributeInstruction, CallDirective, CompiledTemplate, ConditionalBranch, DynamicValue,
    InlinePart, InlineTemplate, LoopDirective, OptionsDirective, OutputDirective, SetDirective,
    TemplateCompiler, TemplateElement, TemplateNode,
};
use values::RecordsMethods;
pub use values::{
    QwebRecords, QwebValue, ValueArithmetic, ValueComparison, ValueDisplay, ValueIterator,
    ValueMethods,
};
