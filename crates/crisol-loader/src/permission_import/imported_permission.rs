use crisol_orm::Operation;

use crate::AccessFileKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedPermission {
    pub xml_id: String,
    pub source: AccessFileKind,
    pub name: String,
    pub model_reference: String,
    pub group_references: Vec<String>,
    pub operations: Vec<Operation>,
    pub domain: Option<String>,
    pub active: bool,
}

impl ImportedPermission {
    pub(crate) fn operations_of(
        read: bool,
        write: bool,
        create: bool,
        unlink: bool,
    ) -> Vec<Operation> {
        let mut operations = Vec::new();
        if read {
            operations.push(Operation::Read);
        }
        if write {
            operations.extend([Operation::Write, Operation::Archive]);
        }
        if create {
            operations.extend([Operation::Create, Operation::Import]);
        }
        if unlink {
            operations.push(Operation::Unlink);
        }
        operations
    }

    pub(crate) fn operations_of_letters(letters: &str) -> Vec<Operation> {
        Self::operations_of(
            letters.contains('r'),
            letters.contains('u'),
            letters.contains('c'),
            letters.contains('d'),
        )
    }
}
