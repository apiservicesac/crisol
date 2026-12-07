use std::sync::Arc;

use crate::{
    CheckConstraint, ConstraintDefinition, Delegation, FieldDefinition, ModelConstraint,
    OnchangeMethod,
};

/// A new model declared by a module (Odoo `_name`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelDefinition {
    pub name: String,
    pub description: String,
    /// Default order, e.g. `"date_order desc, id desc"`.
    pub order: String,
    pub fields: Vec<FieldDefinition>,
    /// Column groups that must be unique together, enforced by a unique index.
    pub unique_constraints: Vec<Vec<String>>,
    /// Parents whose fields this model shows through a many2one (Odoo `_inherits`).
    pub inherits: Vec<Delegation>,
    /// Maintain `parent_path` for `child_of` / `parent_of` (Odoo `_parent_store`).
    pub parent_store: bool,
    /// The many2one to the parent record (Odoo `_parent_name`).
    pub parent_name: String,
    /// Field shown as the record's name (Odoo `_rec_name`); `name` when unset.
    pub rec_name: Option<String>,
    /// The field naming the user who owns a record, for the `own` permission
    /// scope; `user_id` (to `res.users`) or `create_uid` when unset.
    pub owner: Option<String>,
    /// Rust validators run after create and write.
    pub constraints: Vec<ConstraintDefinition>,
    /// SQL `CHECK` constraints of the table.
    pub checks: Vec<CheckConstraint>,
    /// Temporary records (Odoo `TransientModel`): wizards and settings,
    /// deleted once they are older than `TransientVacuum::MAX_AGE_HOURS`.
    pub transient: bool,
    /// Changes to its records go to the audit log (`false` for records
    /// that are logs or bookkeeping themselves: messages, sessions...).
    pub audited: bool,
    /// No table nor records (Odoo `AbstractModel`): a mixin whose fields and
    /// methods models take with `inherit`.
    pub abstract_model: bool,
    /// Abstract models whose fields and methods this model takes (Odoo
    /// `_inherit = ['mail.thread']`), in order.
    pub inherit: Vec<String>,
    /// Methods a form runs when some fields change (Odoo `@api.onchange`).
    pub onchanges: Vec<OnchangeMethod>,
}

impl ModelDefinition {
    pub const DEFAULT_ORDER: &'static str = "id";
    pub const DEFAULT_PARENT_NAME: &'static str = "parent_id";

    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: description.to_owned(),
            order: Self::DEFAULT_ORDER.to_owned(),
            fields: Vec::new(),
            unique_constraints: Vec::new(),
            inherits: Vec::new(),
            parent_store: false,
            parent_name: Self::DEFAULT_PARENT_NAME.to_owned(),
            rec_name: None,
            owner: None,
            constraints: Vec::new(),
            checks: Vec::new(),
            transient: false,
            audited: true,
            abstract_model: false,
            inherit: Vec::new(),
            onchanges: Vec::new(),
        }
    }

    /// Runs the model method `method` when a form changes one of `fields`,
    /// see `OnchangeMethod`.
    pub fn onchange(mut self, fields: &[&str], method: &str) -> Self {
        self.onchanges.push(OnchangeMethod::new(fields, method));
        self
    }

    /// Leaves the model's records out of the audit log: they are a log or
    /// bookkeeping themselves (messages, tracking values, sessions).
    pub fn unaudited(mut self) -> Self {
        self.audited = false;
        self
    }

    /// Makes the records temporary, like Odoo's `TransientModel`.
    pub fn transient(mut self) -> Self {
        self.transient = true;
        self
    }

    /// Makes the model a mixin without table, like Odoo's `AbstractModel`:
    /// models that `inherit` it get its fields and methods.
    pub fn abstract_model(mut self) -> Self {
        self.abstract_model = true;
        self
    }

    /// Takes the fields and methods of an abstract model (Odoo `_inherit`
    /// listing a mixin): fields the model lacks are added, and the mixin's
    /// methods become the model's, which it may override.
    pub fn inherit(mut self, abstract_model: &str) -> Self {
        self.inherit.push(abstract_model.to_owned());
        self
    }

    pub fn order(mut self, order: &str) -> Self {
        self.order = order.to_owned();
        self
    }

    /// Delegation inheritance: `inherits("res.partner", "partner_id")` gives
    /// the model a required many2one `partner_id` (cascade, indexed) and every
    /// `res.partner` field, read, written, searched and ordered as its own.
    /// Creating a record creates its parent in the same batch; deleting it
    /// leaves the parent in place.
    pub fn inherits(mut self, parent_model: &str, link_field: &str) -> Self {
        self.inherits
            .push(Delegation::new(parent_model, link_field));
        self
    }

    /// Keeps a `parent_path` column (`"1/5/12/"`) up to date from the parent
    /// many2one, so `child_of` and `parent_of` become indexed prefix searches.
    pub fn parent_store(mut self) -> Self {
        self.parent_store = true;
        self
    }

    /// The many2one that points to the parent record; `parent_id` by default.
    pub fn parent_name(mut self, field_name: &str) -> Self {
        self.parent_name = field_name.to_owned();
        self
    }

    /// The field naming the user who owns a record (`"user_id"`, or `"id"`
    /// on `res.users` itself), for the `own` permission scope.
    pub fn owner(mut self, field_name: &str) -> Self {
        self.owner = Some(field_name.to_owned());
        self
    }

    /// The field that names a record in many2one inputs and name searches.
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
