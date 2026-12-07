use std::sync::Arc;

use crate::{
    CheckConstraint, ConstraintDefinition, FieldDefinition, ModelConstraint, OnchangeMethod,
};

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
    /// Fields of the extended model whose changes are logged from now on,
    /// with their order (Odoo's `email = fields.Char(tracking=1)` in an
    /// `_inherit` class).
    pub tracking: Vec<(String, u32)>,
    /// Methods a form runs when some fields change, see `OnchangeMethod`.
    pub onchanges: Vec<OnchangeMethod>,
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

    /// Tracks an existing field of the extended model, see
    /// `FieldDefinition::tracking`.
    pub fn tracking(mut self, field_name: &str, sequence: u32) -> Self {
        self.tracking.push((field_name.to_owned(), sequence));
        self
    }

    /// Runs the model method `method` when a form changes one of `fields`,
    /// see `OnchangeMethod` (Odoo's `@api.onchange` in an `_inherit` class).
    pub fn onchange(mut self, fields: &[&str], method: &str) -> Self {
        self.onchanges.push(OnchangeMethod::new(fields, method));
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
