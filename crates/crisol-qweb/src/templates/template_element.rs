use crate::{
    AttributeInstruction, CallDirective, LoopDirective, OptionsDirective, OutputDirective,
    SetDirective, TemplateNode,
};
use crisol_expression::Expression;

/// An element with directives, applied in Odoo's order: groups, foreach,
/// if, call, set, out/field, then the tag with its attributes and content.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TemplateElement {
    /// `None` for `<t>`, which outputs only its content.
    pub tag: Option<String>,
    /// The element as written, for error messages.
    pub location: String,
    pub groups: Option<String>,
    pub foreach: Option<LoopDirective>,
    /// A `t-if` evaluated for each iteration of the element's `t-foreach`.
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
    /// Elements written without a closing tag (Odoo's `VOID_ELEMENTS`).
    pub(crate) const VOID_ELEMENTS: [&'static str; 16] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "menuitem",
        "meta", "param", "source", "track", "wbr",
    ];

    pub(crate) fn is_void(tag: &str) -> bool {
        Self::VOID_ELEMENTS.contains(&tag)
    }
}
