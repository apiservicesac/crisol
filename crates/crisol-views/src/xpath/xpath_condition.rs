use crate::XmlElement;

/// A test inside an XPath predicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XPathCondition {
    /// `@name='value'`
    AttributeEquals { name: String, value: String },
    /// `@name`
    AttributeExists(String),
    /// `hasclass('a', 'b')`: every listed class is present.
    HasClass(Vec<String>),
}

impl XPathCondition {
    pub(crate) fn matches(&self, element: &XmlElement) -> bool {
        match self {
            Self::AttributeEquals { name, value } => {
                element.attribute(name) == Some(value.as_str())
            }
            Self::AttributeExists(name) => element.attribute(name).is_some(),
            Self::HasClass(classes) => {
                let present: Vec<&str> = element
                    .attribute("class")
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect();
                classes
                    .iter()
                    .all(|class| present.contains(&class.as_str()))
            }
        }
    }
}
