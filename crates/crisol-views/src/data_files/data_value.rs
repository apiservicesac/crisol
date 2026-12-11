use crate::XmlElement;

/// The value given to a field by a `<record>` in a data file.
#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    Text(String),
    /// `ref="module.xml_id"`, resolved by the loader.
    Reference(String),
    /// `refs="module.a,module.b"`: the full list of a many2many.
    References(Vec<String>),
    Xml(XmlElement),
    Integer(i64),
    Float(f64),
    Boolean(bool),
}

impl DataValue {
    /// Reads `text` as the scalar `type` of a `<field>` (`int`, `float` or `bool`).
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
