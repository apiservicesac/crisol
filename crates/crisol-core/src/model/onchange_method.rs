/// A model method run when a form changes one of `fields`, before saving
/// (Odoo's `@api.onchange('phone', 'country_id')`): it receives the form's
/// values and answers the values of other fields the form takes.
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

    /// Whether changing `field_name` runs the method.
    pub fn watches(&self, field_name: &str) -> bool {
        self.fields.iter().any(|field| field == field_name)
    }
}
