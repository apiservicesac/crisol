use crate::TemplateNode;

/// A template ready to render: its nodes compiled once, static parts
/// already written as HTML.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledTemplate {
    pub name: String,
    pub nodes: Vec<TemplateNode>,
}
