use std::collections::HashMap;

use crisol_core::FieldValues;

use super::FieldAccessLevel;
use crate::OrmError;

/// The fields of one model a user may not see or not write. Fields not
/// listed are editable.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldAccess {
    model: String,
    levels: HashMap<String, FieldAccessLevel>,
}

impl FieldAccess {
    pub fn new(model: &str, levels: HashMap<String, FieldAccessLevel>) -> Self {
        Self {
            model: model.to_owned(),
            levels: levels
                .into_iter()
                .filter(|(_, level)| *level != FieldAccessLevel::Editable)
                .collect(),
        }
    }

    /// The same access with these levels added; a field keeps its most
    /// restrictive level.
    pub(crate) fn restricting<'f>(
        &self,
        levels: impl IntoIterator<Item = (&'f str, FieldAccessLevel)>,
    ) -> Self {
        let mut access = self.clone();
        for (field_name, level) in levels {
            if level < access.level(field_name) {
                access.levels.insert(field_name.to_owned(), level);
            }
        }
        access
    }

    /// Everything editable.
    pub fn unrestricted(model: &str) -> Self {
        Self::new(model, HashMap::new())
    }

    pub fn level(&self, field_name: &str) -> FieldAccessLevel {
        self.levels
            .get(field_name)
            .copied()
            .unwrap_or(FieldAccessLevel::Editable)
    }

    pub fn is_hidden(&self, field_name: &str) -> bool {
        self.level(field_name) == FieldAccessLevel::Hidden
    }

    pub(crate) fn is_unrestricted(&self) -> bool {
        self.levels.is_empty()
    }

    /// Restricted fields and their level, sorted by name.
    pub fn restricted(&self) -> Vec<(&str, FieldAccessLevel)> {
        let mut restricted: Vec<(&str, FieldAccessLevel)> = self
            .levels
            .iter()
            .map(|(name, level)| (name.as_str(), *level))
            .collect();
        restricted.sort();
        restricted
    }

    /// Fails on the first value of a hidden or read-only field.
    pub(crate) fn ensure_writable(&self, values: &FieldValues) -> Result<(), OrmError> {
        match values
            .field_names()
            .find(|field_name| self.level(field_name) != FieldAccessLevel::Editable)
        {
            Some(field_name) => Err(self.denied(field_name)),
            None => Ok(()),
        }
    }

    /// Fails on the first hidden field of the list (groupings, sums).
    pub(crate) fn ensure_visible(&self, field_names: &[&str]) -> Result<(), OrmError> {
        match field_names
            .iter()
            .find(|field_name| self.is_hidden(field_name))
        {
            Some(field_name) => Err(self.denied(field_name)),
            None => Ok(()),
        }
    }

    pub fn denied(&self, field_name: &str) -> OrmError {
        OrmError::FieldAccessDenied {
            model: self.model.clone(),
            field: field_name.to_owned(),
        }
    }
}
