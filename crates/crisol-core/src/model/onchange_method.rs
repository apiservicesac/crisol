#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnchangeMethod {
    pub fields: Vec<String>,
    pub method: String,
}

impl OnchangeMethod {
    pub fn new(fields: &[&str], method: &str) -> Self {
        Self {
            fields: fields.iter().map(|field| (*field).to_owned()).collect(),
            method: method.to_owned(),
        }
    }

    pub fn watches(&self, field_name: &str) -> bool {
        self.fields.iter().any(|field| field == field_name)
    }
}
