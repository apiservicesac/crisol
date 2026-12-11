use crate::XmlElement;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewDefinition {
    pub xml_id: String,
    pub model: String,
    pub inherit_id: Option<String>,
    pub priority: i32,
    pub load_order: usize,
    pub arch: XmlElement,
}
