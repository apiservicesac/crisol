use crate::{ViewError, ViewExpression, ViewExpressionParser, XmlElement, XmlNode};

/// Rewrites the Python expressions of an arch into JSON ASTs, so the web
/// client never parses Python: the modifiers and decorations
/// (`decoration-muted`) of every element and the
/// `context` dict of buttons and fields (dropped when it is not a dict of
/// expressions the client can evaluate): a button's are the arguments of its
/// method, a one2many's the defaults of its new lines.
pub struct ViewExpressionCompiler;

impl ViewExpressionCompiler {
    pub(crate) const EXPRESSION_ATTRIBUTES: [&'static str; 4] =
        ["invisible", "readonly", "required", "column_invisible"];
    /// `decoration-muted`, `decoration-danger`...: when a list row or field is styled.
    pub(crate) const DECORATION_PREFIX: &'static str = "decoration-";
    pub(crate) const CONTEXT_ELEMENTS: [&'static str; 2] = ["button", "field"];
    pub(crate) const CONTEXT: &'static str = "context";

    pub fn compile_arch(arch: &XmlElement) -> Result<XmlElement, ViewError> {
        let mut compiled = arch.clone();
        Self::compile_element(&mut compiled)?;
        Ok(compiled)
    }

    fn compile_context(element: &mut XmlElement) {
        element.attributes.retain_mut(|attribute| {
            if attribute.name != Self::CONTEXT {
                return true;
            }
            match ViewExpressionParser::parse(&attribute.value) {
                Ok(dict @ ViewExpression::Dict(_)) => {
                    attribute.value = dict.to_json().to_string();
                    true
                }
                _ => false,
            }
        });
    }

    fn compile_element(element: &mut XmlElement) -> Result<(), ViewError> {
        for attribute in element.attributes.iter_mut().filter(|attribute| {
            Self::EXPRESSION_ATTRIBUTES.contains(&attribute.name.as_str())
                || attribute.name.starts_with(Self::DECORATION_PREFIX)
        }) {
            attribute.value = ViewExpressionParser::parse(&attribute.value)?
                .to_json()
                .to_string();
        }
        if Self::CONTEXT_ELEMENTS.contains(&element.name.as_str()) {
            Self::compile_context(element);
        }
        element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
            .try_for_each(Self::compile_element)
    }
}
