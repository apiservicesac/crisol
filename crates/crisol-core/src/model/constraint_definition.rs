use std::fmt;
use std::sync::Arc;

use super::ModelConstraint;

#[derive(Clone)]
pub struct ConstraintDefinition {
    pub name: String,
    pub fields: Vec<String>,
    pub checker: Arc<dyn ModelConstraint>,
}

impl ConstraintDefinition {
    pub fn new(name: &str, fields: &[&str], checker: Arc<dyn ModelConstraint>) -> Self {
        Self {
            name: name.to_owned(),
            fields: fields.iter().map(|field| (*field).to_owned()).collect(),
            checker,
        }
    }
}

impl fmt::Debug for ConstraintDefinition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "ConstraintDefinition({}, fields: {:?})",
            self.name, self.fields
        )
    }
}

impl PartialEq for ConstraintDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.fields == other.fields
            && Arc::ptr_eq(&self.checker, &other.checker)
    }
}
