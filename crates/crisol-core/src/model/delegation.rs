#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delegation {
    pub parent_model: String,
    pub link_field: String,
}

impl Delegation {
    pub fn new(parent_model: &str, link_field: &str) -> Self {
        Self {
            parent_model: parent_model.to_owned(),
            link_field: link_field.to_owned(),
        }
    }
}
