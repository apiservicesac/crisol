use std::sync::Arc;

use crate::{CheckConstraint, ConstraintDefinition, FieldDefinition, ModelConstraint};

/// Fields that a module adds to (or redefines on) an existing model (Odoo `_inherit`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelExtension {
    pub model: String,
    pub fields: Vec<FieldDefinition>,
    pub constraints: Vec<ConstraintDefinition>,
    pub checks: Vec<CheckConstraint>,
    /// Abstract models the extended model takes from now on (Odoo
    /// `_inherit = ['res.partner', 'mail.thread']`).
    pub inherit: Vec<String>,
}

impl ModelExtension {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_owned(),
            fields: Vec::new(),
            constraints: Vec::new(),
            checks: Vec::new(),
            inherit: Vec::new(),
        }
    }

    pub fn field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }

    /// Makes the extended model take the fields and methods of an abstract
    /// model, see `ModelDefinition::inherit`.
    pub fn inherit(mut self, abstract_model: &str) -> Self {
        self.inherit.push(abstract_model.to_owned());
        self
    }

    /// Adds a Rust validator run after create and write, see `ModelConstraint`.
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

    /// Adds a SQL `CHECK (expression)` constraint to the model's table.
    pub fn check(mut self, name: &str, expression: &str, message: &str) -> Self {
        self.checks
            .push(CheckConstraint::new(name, expression, message));
        self
    }
}
