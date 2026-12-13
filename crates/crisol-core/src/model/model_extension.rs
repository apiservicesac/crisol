use std::sync::Arc;

use crate::{
    CheckConstraint, CodeTerm, ConstraintDefinition, FieldDefinition, ModelConstraint,
    OnchangeMethod,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ModelExtension {
    pub model: String,
    pub fields: Vec<FieldDefinition>,
    pub constraints: Vec<ConstraintDefinition>,
    pub checks: Vec<CheckConstraint>,
    pub inherit: Vec<String>,
    pub tracking: Vec<(String, u32)>,
    pub onchanges: Vec<OnchangeMethod>,
    pub owner: Option<String>,
    pub company: Option<String>,
}

impl ModelExtension {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_owned(),
            fields: Vec::new(),
            constraints: Vec::new(),
            checks: Vec::new(),
            inherit: Vec::new(),
            tracking: Vec::new(),
            onchanges: Vec::new(),
            owner: None,
            company: None,
        }
    }

    pub fn field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }

    pub fn inherit(mut self, abstract_model: &str) -> Self {
        self.inherit.push(abstract_model.to_owned());
        self
    }

    pub fn owner(mut self, field_name: &str) -> Self {
        self.owner = Some(field_name.to_owned());
        self
    }

    pub fn company(mut self, field_name: &str) -> Self {
        self.company = Some(field_name.to_owned());
        self
    }

    pub fn tracking(mut self, field_name: &str, sequence: u32) -> Self {
        self.tracking.push((field_name.to_owned(), sequence));
        self
    }

    pub fn onchange(mut self, fields: &[&str], method: &str) -> Self {
        self.onchanges.push(OnchangeMethod::new(fields, method));
        self
    }

    pub fn constraint(
        mut self,
        name: &str,
        fields: &[&str],
        checker: Arc<dyn ModelConstraint>,
    ) -> Self {
        self.constraints
            .push(ConstraintDefinition::new(name, fields, checker));
        self
    }

    pub fn check(mut self, name: &str, expression: &str, message: CodeTerm) -> Self {
        self.checks
            .push(CheckConstraint::new(name, expression, message));
        self
    }
}
