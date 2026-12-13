use std::sync::Arc;

use crate::{
    CheckConstraint, CodeTerm, ConstraintDefinition, Delegation, FieldDefinition, ModelConstraint,
    OnchangeMethod, Order,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ModelDefinition {
    pub name: String,
    pub description: String,
    pub order: Order,
    pub fields: Vec<FieldDefinition>,
    pub unique_constraints: Vec<Vec<String>>,
    pub inherits: Vec<Delegation>,
    pub parent_store: bool,
    pub parent_name: String,
    pub rec_name: Option<String>,
    pub owner: Option<String>,
    pub company: Option<String>,
    pub constraints: Vec<ConstraintDefinition>,
    pub checks: Vec<CheckConstraint>,
    pub transient: bool,
    pub abstract_model: bool,
    pub inherit: Vec<String>,
    pub onchanges: Vec<OnchangeMethod>,
}

impl ModelDefinition {
    pub const DEFAULT_ORDER: &'static str = "id";
    pub const DEFAULT_PARENT_NAME: &'static str = "parent_id";

    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: description.to_owned(),
            order: Order::by(Self::DEFAULT_ORDER),
            fields: Vec::new(),
            unique_constraints: Vec::new(),
            inherits: Vec::new(),
            parent_store: false,
            parent_name: Self::DEFAULT_PARENT_NAME.to_owned(),
            rec_name: None,
            owner: None,
            company: None,
            constraints: Vec::new(),
            checks: Vec::new(),
            transient: false,
            abstract_model: false,
            inherit: Vec::new(),
            onchanges: Vec::new(),
        }
    }

    pub fn onchange(mut self, fields: &[&str], method: &str) -> Self {
        self.onchanges.push(OnchangeMethod::new(fields, method));
        self
    }

    pub fn transient(mut self) -> Self {
        self.transient = true;
        self
    }

    pub fn abstract_model(mut self) -> Self {
        self.abstract_model = true;
        self
    }

    pub fn inherit(mut self, abstract_model: &str) -> Self {
        self.inherit.push(abstract_model.to_owned());
        self
    }

    pub fn order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    pub fn inherits(mut self, parent_model: &str, link_field: &str) -> Self {
        self.inherits
            .push(Delegation::new(parent_model, link_field));
        self
    }

    pub fn parent_store(mut self) -> Self {
        self.parent_store = true;
        self
    }

    pub fn parent_name(mut self, field_name: &str) -> Self {
        self.parent_name = field_name.to_owned();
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

    pub fn rec_name(mut self, field_name: &str) -> Self {
        self.rec_name = Some(field_name.to_owned());
        self
    }

    pub fn field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }

    pub fn unique(mut self, field_names: &[&str]) -> Self {
        self.unique_constraints
            .push(field_names.iter().map(|name| (*name).to_owned()).collect());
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
