//! Odoo-compatible XML views and data files: XML tree, XPath subset, view
//! inheritance, data file parsing and view expression compilation.

mod data_files;
mod expressions;
mod inheritance;
pub mod view_error;
mod xml;
mod xpath;

pub use data_files::{
    DataField, DataFile, DataFileParser, DataRecord, DataValue, DeclaredField, DeclaredModel,
    SelectionOption,
};
pub use expressions::{
    ComparisonOperator, ViewExpression, ViewExpressionCompiler, ViewExpressionParser, ViewLiteral,
};
pub use inheritance::{ArchTerms, ViewDefinition, ViewInheritance, ViewResolver};
pub use view_error::ViewError;
pub use xml::{XmlAttribute, XmlDocumentParser, XmlDocumentWriter, XmlElement, XmlNode};
pub use xpath::XPathExpression;
