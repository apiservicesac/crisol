use std::collections::HashMap;

use crisol_core::{
    CheckConstraint, ConstraintDefinition, CrisolError, Delegation, FieldComputation,
    FieldDefinition, FieldIndex, FieldKind, ModelDefinition, OnDelete, OnchangeMethod,
};

/// A model after every module's extensions have been merged: the final
/// field list and the table that stores it.
#[derive(Debug, Clone)]
pub struct ModelSchema {
    pub name: String,
    pub description: String,
    pub table: String,
    pub order: String,
    /// Module that declared the model, then every module that extended it.
    pub modules: Vec<String>,
    pub unique_constraints: Vec<Vec<String>>,
    /// The many2one to the parent record when `parent_path` is maintained.
    pub parent_store: Option<String>,
    /// Parents shown through a many2one (Odoo `_inherits`).
    pub delegations: Vec<Delegation>,
    /// The field naming records, resolved by the registry: the declared
    /// `rec_name`, else `name` when the model has it.
    pub rec_name: Option<String>,
    /// The declared owner field, see `owner_field`.
    pub owner: Option<String>,
    /// Rust validators of every module, run after create and write.
    pub constraints: Vec<ConstraintDefinition>,
    /// SQL `CHECK` constraints of every module.
    pub checks: Vec<CheckConstraint>,
    /// Temporary records, vacuumed by `TransientVacuum`.
    pub transient: bool,
    /// A mixin without table (Odoo `AbstractModel`), see `inherit`.
    pub abstract_model: bool,
    /// The abstract models whose fields and methods the model took, those
    /// they inherit included, resolved by the registry.
    pub inherit: Vec<String>,
    /// Methods a form runs when some fields change, of every module.
    pub onchanges: Vec<OnchangeMethod>,
    fields: Vec<FieldDefinition>,
    positions: HashMap<String, usize>,
    /// Modules that declared or redefined each field (for delegated
    /// fields, the parent's), in load order.
    field_modules: HashMap<String, Vec<String>>,
}

impl ModelSchema {
    pub const ID: &'static str = "id";
    pub const CREATE_DATE: &'static str = "create_date";
    pub const WRITE_DATE: &'static str = "write_date";
    pub const CREATE_UID: &'static str = "create_uid";
    pub const WRITE_UID: &'static str = "write_uid";
    pub const COMPANY_ID: &'static str = "company_id";
    pub const USER_ID: &'static str = "user_id";
    pub const USER_MODEL: &'static str = "res.users";
    /// The materialized path of hierarchical models: `"1/5/12/"`.
    pub const PARENT_PATH: &'static str = "parent_path";
    /// The default `rec_name`.
    pub const NAME: &'static str = "name";
    /// The boolean field that archives a record when false; searches skip
    /// archived records unless the domain mentions it.
    pub const ACTIVE: &'static str = "active";
    /// The many2one holding the currency of the monetary fields of a model.
    pub const CURRENCY_FIELD: &'static str = "currency_id";

    pub fn from_definition(definition: ModelDefinition, module: &str) -> Self {
        let mut schema = Self {
            table: definition.name.replace('.', "_"),
            name: definition.name,
            description: definition.description,
            order: definition.order,
            modules: vec![module.to_owned()],
            unique_constraints: definition.unique_constraints,
            parent_store: definition
                .parent_store
                .then(|| definition.parent_name.clone()),
            delegations: definition.inherits,
            rec_name: definition.rec_name,
            owner: definition.owner,
            constraints: definition.constraints,
            checks: definition.checks,
            transient: definition.transient,
            abstract_model: definition.abstract_model,
            inherit: definition.inherit,
            onchanges: definition.onchanges,
            fields: Vec::new(),
            positions: HashMap::new(),
            field_modules: HashMap::new(),
        };
        for field in Self::magic_fields() {
            schema.put_field(field);
        }
        for field in definition.fields {
            schema.put_field(field);
        }
        if schema.parent_store.is_some() {
            let mut parent_path = FieldDefinition::char(Self::PARENT_PATH)
                .string("Parent path")
                .readonly();
            parent_path.index = FieldIndex::Prefix;
            schema.put_field(parent_path);
        }
        for delegation in schema.delegations.clone() {
            let link = schema
                .field(&delegation.link_field)
                .cloned()
                .unwrap_or_else(|_| {
                    FieldDefinition::many2one(&delegation.link_field, &delegation.parent_model)
                });
            let mut link = link.required().on_delete(OnDelete::Cascade);
            link.index = FieldIndex::Btree;
            schema.put_field(link);
        }
        let names: Vec<String> = schema
            .fields
            .iter()
            .map(|field| field.name.clone())
            .collect();
        for name in names {
            schema.add_field_module(&name, module);
        }
        schema
    }

    /// Records that a module declared or redefined a field.
    pub fn add_field_module(&mut self, field_name: &str, module: &str) {
        let modules = self.field_modules.entry(field_name.to_owned()).or_default();
        if !modules.iter().any(|known| known == module) {
            modules.push(module.to_owned());
        }
    }

    /// Modules that declared or redefined the field, the declaring one first.
    pub fn field_modules(&self, field_name: &str) -> &[String] {
        self.field_modules
            .get(field_name)
            .map_or(&[], Vec::as_slice)
    }

    /// Whether the model took the fields and methods of an abstract model
    /// (`mail.thread`), directly or through another one.
    pub fn inherits_from(&self, abstract_model: &str) -> bool {
        self.inherit.iter().any(|name| name == abstract_model)
    }

    /// Whether changing the field in a form runs an onchange method.
    pub fn triggers_onchange(&self, field_name: &str) -> bool {
        self.onchanges
            .iter()
            .any(|onchange| onchange.watches(field_name))
    }

    /// Fields shown from a delegation parent, read and written through its link.
    pub fn delegated_fields(&self) -> impl Iterator<Item = &FieldDefinition> {
        self.fields.iter().filter(|field| field.is_delegated())
    }

    /// Adds a field, or replaces it when an extension redefines it.
    pub fn put_field(&mut self, field: FieldDefinition) {
        match self.positions.get(&field.name) {
            Some(position) => self.fields[*position] = field,
            None => {
                self.positions.insert(field.name.clone(), self.fields.len());
                self.fields.push(field);
            }
        }
    }

    pub fn field(&self, name: &str) -> Result<&FieldDefinition, CrisolError> {
        self.positions
            .get(name)
            .map(|position| &self.fields[*position])
            .ok_or_else(|| CrisolError::UnknownField {
                model: self.name.clone(),
                field: name.to_owned(),
            })
    }

    pub fn has_field(&self, name: &str) -> bool {
        self.positions.contains_key(name)
    }

    pub fn fields(&self) -> &[FieldDefinition] {
        &self.fields
    }

    pub fn column_fields(&self) -> impl Iterator<Item = &FieldDefinition> {
        self.fields.iter().filter(|field| field.has_column())
    }

    /// Stored fields computed from the same record, each after the computed
    /// fields it depends on, otherwise in declaration order.
    pub fn same_record_computed_fields(&self) -> impl Iterator<Item = &FieldDefinition> {
        let mut pending: Vec<&FieldDefinition> = self
            .fields
            .iter()
            .filter(|field| {
                matches!(
                    field.computation,
                    Some(FieldComputation::SameRecord { stored: true, .. })
                )
            })
            .collect();
        let mut ordered: Vec<&FieldDefinition> = Vec::with_capacity(pending.len());
        while !pending.is_empty() {
            let position = pending
                .iter()
                .position(|field| {
                    let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation
                    else {
                        return true;
                    };
                    !depends.iter().any(|depend| {
                        pending
                            .iter()
                            .any(|other| other.name == *depend && other.name != field.name)
                    })
                })
                .unwrap_or(0);
            ordered.push(pending.remove(position));
        }
        ordered.into_iter()
    }

    /// The field naming the user who owns a record: the declared one, else
    /// `user_id` when it is a many2one to `res.users`, else `create_uid`.
    pub fn owner_field(&self) -> &str {
        if let Some(owner) = &self.owner {
            return owner;
        }
        let user_link = self.field(Self::USER_ID).is_ok_and(|field| {
            matches!(&field.kind, FieldKind::Many2one { comodel, .. } if comodel == Self::USER_MODEL)
                && field.has_column()
        });
        if user_link {
            Self::USER_ID
        } else {
            Self::CREATE_UID
        }
    }

    pub fn is_magic(name: &str) -> bool {
        matches!(
            name,
            Self::ID | Self::CREATE_DATE | Self::WRITE_DATE | Self::CREATE_UID | Self::WRITE_UID
        )
    }

    fn magic_fields() -> [FieldDefinition; 5] {
        [
            FieldDefinition::integer(Self::ID).string("ID").readonly(),
            FieldDefinition::datetime(Self::CREATE_DATE)
                .string("Created on")
                .readonly(),
            FieldDefinition::datetime(Self::WRITE_DATE)
                .string("Last updated on")
                .readonly(),
            FieldDefinition::integer(Self::CREATE_UID)
                .string("Created by")
                .readonly(),
            FieldDefinition::integer(Self::WRITE_UID)
                .string("Last updated by")
                .readonly(),
        ]
    }
}
