use crate::XmlElement;

#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    Text(String),
    Reference(String),
    References(Vec<String>),
    Xml(XmlElement),
    Integer(i64),
    Float(f64),
    Boolean(bool),
}

impl DataValue {
    pub(crate) fn parse_scalar(value_type: &str, text: &str) -> Option<Self> {
        match value_type {
            "int" => text.parse().ok().map(Self::Integer),
            "float" => text.parse().ok().map(Self::Float),
            "bool" => Self::parse_boolean(text).map(Self::Boolean),
            _ => None,
        }
    }

    pub fn parse_boolean(text: &str) -> Option<bool> {
        match text {
            "1" | "True" | "true" => Some(true),
            "0" | "False" | "false" => Some(false),
            _ => None,
        }
    }
}
