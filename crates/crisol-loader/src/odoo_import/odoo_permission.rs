use crate::OdooPermissionSource;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OdooPermission {
    pub xml_id: String,
    pub source: OdooPermissionSource,
    pub name: String,
    pub model_reference: String,
    pub group_references: Vec<String>,
    pub operations: Vec<String>,
    pub domain: Option<String>,
    pub active: bool,
}

impl OdooPermission {
    pub(crate) fn operations_of(
        read: bool,
        write: bool,
        create: bool,
        unlink: bool,
    ) -> Vec<String> {
        let mut operations = Vec::new();
        if read {
            operations.push("read");
        }
        if write {
            operations.extend(["write", "archive"]);
        }
        if create {
            operations.extend(["create", "import"]);
        }
        if unlink {
            operations.push("unlink");
        }
        operations.into_iter().map(str::to_owned).collect()
    }

    pub(crate) fn operations_of_letters(letters: &str) -> Vec<String> {
        Self::operations_of(
            letters.contains('r'),
            letters.contains('u'),
            letters.contains('c'),
            letters.contains('d'),
        )
    }
}
