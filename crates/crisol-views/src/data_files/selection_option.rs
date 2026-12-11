use crate::{ViewError, XmlElement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionOption {
    pub value: String,
    pub label: String,
}

impl SelectionOption {
    pub(crate) fn from_element(element: &XmlElement) -> Result<Self, ViewError> {
        Ok(Self {
            value: element.required_attribute("value")?.to_string(),
            label: element.text().trim().to_string(),
        })
    }
}
