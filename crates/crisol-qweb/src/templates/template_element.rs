use crate::{
    AttributeInstruction, CallDirective, LoopDirective, OptionsDirective, OutputDirective,
    SetDirective, TemplateNode,
};
use crisol_expression::Expression;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TemplateElement {
    pub tag: Option<String>,
    pub location: String,
    pub groups: Option<String>,
    pub foreach: Option<LoopDirective>,
    pub condition: Option<Expression>,
    pub log: Option<Expression>,
    pub call: Option<CallDirective>,
    pub set: Option<SetDirective>,
    pub output: Option<OutputDirective>,
    pub options: OptionsDirective,
    pub attributes: Vec<AttributeInstruction>,
    pub children: Vec<TemplateNode>,
}

impl TemplateElement {
    pub(crate) const VOID_ELEMENTS: [&'static str; 16] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "menuitem",
        "meta", "param", "source", "track", "wbr",
    ];

    pub(crate) fn is_void(tag: &str) -> bool {
        Self::VOID_ELEMENTS.contains(&tag)
    }
}
