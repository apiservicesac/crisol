use crate::XmlElement;

/// A stored view: a root view (`inherit_id` is `None`) or an extension of another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewDefinition {
    pub xml_id: String,
    pub model: String,
    pub inherit_id: Option<String>,
    pub priority: i32,
    /// Position in module loading order; breaks priority ties.
    pub load_order: usize,
    pub arch: XmlElement,
}
