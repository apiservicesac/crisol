use crate::TemplateNode;

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledTemplate {
    pub name: String,
    pub nodes: Vec<TemplateNode>,
}
