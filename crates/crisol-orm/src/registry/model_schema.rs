use std::collections::HashMap;

use crisol_core::{
    CheckConstraint, ConstraintDefinition, CrisolError, Delegation, FieldComputation,
    FieldDefinition, FieldIndex, ModelDefinition, OnDelete, OnchangeMethod, Order,
};

use super::ComputeOrder;

#[derive(Debug, Clone)]
pub struct ModelSchema {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) table: String,
    pub(crate) order: Order,
    pub(crate) modules: Vec<String>,
    pub(crate) unique_constraints: Vec<Vec<String>>,
    pub(crate) parent_store: Option<String>,
    pub(crate) delegations: Vec<Delegation>,
    pub(crate) rec_name: Option<String>,
    pub(crate) owner: Option<String>,
    pub(crate) company: Option<String>,
    pub(crate) constraints: Vec<ConstraintDefinition>,
    pub(crate) checks: Vec<CheckConstraint>,
    pub(crate) transient: bool,
    pub(crate) abstract_model: bool,
    pub(crate) inherit: Vec<String>,
    pub(crate) onchanges: Vec<OnchangeMethod>,
    fields: Vec<FieldDefinition>,
    positions: HashMap<String, usize>,
    field_modules: HashMap<String, Vec<String>>,
}

impl ModelSchema {
    pub const ID: &'static str = "id";
    pub const CREATE_DATE: &'static str = "create_date";
    pub const WRITE_DATE: &'static str = "write_date";
    pub const CREATE_UID: &'static str = "create_uid";
    pub const WRITE_UID: &'static str = "write_uid";
    pub(crate) const PARENT_PATH: &'static str = "parent_path";
    pub const NAME: &'static str = "name";
    pub const ACTIVE: &'static str = "active";
    pub(crate) const CURRENCY_FIELD: &'static str = "currency_id";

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
            company: definition.company,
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

    pub(crate) fn add_module(&mut self, module: &str) {
        if !self.modules.iter().any(|known| known == module) {
            self.modules.push(module.to_owned());
        }
    }

    pub(crate) fn add_inherit(&mut self, model: &str) {
        if !self.inherit.iter().any(|known| known == model) {
            self.inherit.push(model.to_owned());
        }
    }

    pub(crate) fn add_field_module(&mut self, field_name: &str, module: &str) {
        let modules = self.field_modules.entry(field_name.to_owned()).or_default();
        if !modules.iter().any(|known| known == module) {
            modules.push(module.to_owned());
        }
    }

    pub fn field_modules(&self, field_name: &str) -> &[String] {
        self.field_modules
            .get(field_name)
            .map_or(&[], Vec::as_slice)
    }

    pub fn inherits_from(&self, abstract_model: &str) -> bool {
        self.inherit.iter().any(|name| name == abstract_model)
    }

    pub fn triggers_onchange(&self, field_name: &str) -> bool {
        self.onchanges
            .iter()
            .any(|onchange| onchange.watches(field_name))
    }

    pub(crate) fn put_field(&mut self, field: FieldDefinition) {
        match self.positions.get(&field.name) {
            Some(position) => self.fields[*position] = field,
            None => {
                self.positions.insert(field.name.clone(), self.fields.len());
                self.fields.push(field);
            }
        }
    }

    pub(crate) fn fields_mut(&mut self) -> impl Iterator<Item = &mut FieldDefinition> {
        self.fields.iter_mut()
    }

    pub(crate) fn field_mut(&mut self, name: &str) -> Result<&mut FieldDefinition, CrisolError> {
        match self.positions.get(name) {
            Some(position) => Ok(&mut self.fields[*position]),
            None => Err(CrisolError::UnknownField {
                model: self.name.clone(),
                field: name.to_owned(),
            }),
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

    pub(crate) fn same_record_computed_fields(&self) -> impl Iterator<Item = &FieldDefinition> {
        ComputeOrder::sort(self.stored_same_record_fields()).into_iter()
    }

    pub(crate) fn stored_same_record_fields(&self) -> impl Iterator<Item = &FieldDefinition> {
        self.fields.iter().filter(|field| {
            matches!(
                field.computation,
                Some(FieldComputation::SameRecord { stored: true, .. })
            )
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn table(&self) -> &str {
        &self.table
    }

    pub fn order(&self) -> &Order {
        &self.order
    }

    pub fn modules(&self) -> &[String] {
        &self.modules
    }

    pub fn unique_constraints(&self) -> &[Vec<String>] {
        &self.unique_constraints
    }

    pub fn parent_store(&self) -> Option<&str> {
        self.parent_store.as_deref()
    }

    pub fn delegations(&self) -> &[Delegation] {
        &self.delegations
    }

    pub fn rec_name(&self) -> Option<&str> {
        self.rec_name.as_deref()
    }

    pub fn constraints(&self) -> &[ConstraintDefinition] {
        &self.constraints
    }

    pub fn checks(&self) -> &[CheckConstraint] {
        &self.checks
    }

    pub fn is_transient(&self) -> bool {
        self.transient
    }

    pub fn is_abstract(&self) -> bool {
        self.abstract_model
    }

    pub fn inherit(&self) -> &[String] {
        &self.inherit
    }

    pub fn onchanges(&self) -> &[OnchangeMethod] {
        &self.onchanges
    }

    pub fn owner_field(&self) -> &str {
        self.owner.as_deref().unwrap_or(Self::CREATE_UID)
    }

    pub fn company_field(&self) -> Option<&str> {
        self.company.as_deref()
    }

    pub(crate) const MAGIC_FIELDS: [&'static str; 5] = [
        Self::ID,
        Self::CREATE_DATE,
        Self::WRITE_DATE,
        Self::CREATE_UID,
        Self::WRITE_UID,
    ];

    pub fn is_magic(name: &str) -> bool {
        Self::MAGIC_FIELDS.contains(&name)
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
