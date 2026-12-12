use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};
use crisol_orm::Operation;

use crate::GrantedOperations;

pub(crate) struct GrantOperationFlag {
    field: &'static str,
    operation: Operation,
}

impl GrantOperationFlag {
    pub(crate) const OPERATIONS_FIELD: &'static str = "operations";
    pub(crate) const READ: Self = Self::new("perm_read", Operation::Read);
    pub(crate) const CREATE: Self = Self::new("perm_create", Operation::Create);
    pub(crate) const WRITE: Self = Self::new("perm_write", Operation::Write);
    pub(crate) const UNLINK: Self = Self::new("perm_unlink", Operation::Unlink);
    pub(crate) const ARCHIVE: Self = Self::new("perm_archive", Operation::Archive);
    pub(crate) const EXPORT: Self = Self::new("perm_export", Operation::Export);
    pub(crate) const IMPORT: Self = Self::new("perm_import", Operation::Import);
    pub(crate) const PRINT: Self = Self::new("perm_print", Operation::Print);

    const fn new(field: &'static str, operation: Operation) -> Self {
        Self { field, operation }
    }

    fn operations(values: &FieldValues) -> Result<GrantedOperations, CrisolError> {
        let text = values
            .get(Self::OPERATIONS_FIELD)
            .and_then(Value::as_text)
            .unwrap_or_default();
        GrantedOperations::parse(text).map_err(|error| CrisolError::Validation(error.to_string()))
    }
}

impl FieldComputer for GrantOperationFlag {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(Value::Boolean(
            Self::operations(record)?.covers(&self.operation),
        ))
    }
}

impl FieldInverse for GrantOperationFlag {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let checked = matches!(values.get(self.field), Some(Value::Boolean(true)));
        let operations = Self::operations(values)?.with(&self.operation, checked);
        Ok(FieldValues::new().with(Self::OPERATIONS_FIELD, operations.to_string()))
    }
}
