use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};
use crisol_orm::Operation;

/// One checkbox per standard operation of a permission (`perm_read`,
/// `perm_create`... as Odoo's `ir.model.access`): checked when `operations`
/// names it (or holds `*`); checking or unchecking it adds or removes it,
/// keeping the named operations. Only an interface over `operations`, which
/// the permission engine reads.
pub struct GrantOperationFlag {
    pub field: &'static str,
    pub operation: &'static str,
}

impl GrantOperationFlag {
    pub const OPERATIONS_FIELD: &'static str = "operations";
    pub const READ: Self = Self::new("perm_read", Operation::READ);
    pub const CREATE: Self = Self::new("perm_create", Operation::CREATE);
    pub const WRITE: Self = Self::new("perm_write", Operation::WRITE);
    pub const UNLINK: Self = Self::new("perm_unlink", Operation::UNLINK);
    pub const ARCHIVE: Self = Self::new("perm_archive", Operation::ARCHIVE);
    pub const EXPORT: Self = Self::new("perm_export", Operation::EXPORT);
    pub const IMPORT: Self = Self::new("perm_import", Operation::IMPORT);
    pub const PRINT: Self = Self::new("perm_print", Operation::PRINT);

    const fn new(field: &'static str, operation: &'static str) -> Self {
        Self { field, operation }
    }

    /// The operations a permission lists; `*` stands for every standard one.
    fn operations(values: &FieldValues) -> Vec<String> {
        let listed: Vec<String> = values
            .get(Self::OPERATIONS_FIELD)
            .and_then(Value::as_text)
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|operation| !operation.is_empty())
            .map(str::to_owned)
            .collect();
        if !listed.iter().any(|operation| operation == Operation::ALL) {
            return listed;
        }
        let mut expanded: Vec<String> = Operation::STANDARD
            .iter()
            .map(|operation| (*operation).to_owned())
            .collect();
        expanded.extend(
            listed.into_iter().filter(|operation| {
                operation != Operation::ALL && !Operation::is_standard(operation)
            }),
        );
        expanded
    }
}

impl FieldComputer for GrantOperationFlag {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let operations = record
            .get(Self::OPERATIONS_FIELD)
            .and_then(Value::as_text)
            .unwrap_or_default();
        Ok(Value::Boolean(operations.split(',').map(str::trim).any(
            |operation| operation == self.operation || operation == Operation::ALL,
        )))
    }
}

impl FieldInverse for GrantOperationFlag {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let checked = matches!(values.get(self.field), Some(Value::Boolean(true)));
        let mut operations: Vec<String> = Self::operations(values)
            .into_iter()
            .filter(|operation| operation != self.operation)
            .collect();
        if checked {
            operations.push(self.operation.to_owned());
        }
        let standard = Operation::STANDARD
            .iter()
            .filter(|standard| operations.iter().any(|operation| operation == *standard))
            .map(|standard| (*standard).to_owned());
        let named = operations
            .iter()
            .filter(|operation| !Operation::is_standard(operation))
            .cloned();
        let ordered: Vec<String> = standard.chain(named).collect();
        Ok(FieldValues::new().with(Self::OPERATIONS_FIELD, ordered.join(",")))
    }
}
