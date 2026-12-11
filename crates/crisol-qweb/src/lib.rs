//! A QWeb template engine with Python-like expressions.

mod expressions;
pub mod qweb_error;
mod rendering;
mod templates;
mod values;

pub(crate) use expressions::BuiltinFunction;
pub use expressions::{ExpressionEvaluator, FormatPart, FormatString, QwebLambda};
pub use qweb_error::QwebError;
use rendering::TextFormatter;
pub use rendering::{HtmlEscaper, QwebContext, QwebRenderer, QwebScope};
pub use templates::{
    AttributeInstruction, CallDirective, CompiledTemplate, ConditionalBranch, DynamicValue,
    InlinePart, InlineTemplate, LoopDirective, OptionsDirective, OutputDirective, SetDirective,
    TemplateCompiler, TemplateElement, TemplateNode,
};
use values::RecordsMethods;
pub(crate) use values::ValueComparison;
pub(crate) use values::ValueIterator;
pub use values::{QwebRecords, QwebValue, ValueArithmetic, ValueDisplay, ValueMethods};
