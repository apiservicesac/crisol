use crate::OdooPermissionSource;

/// One Odoo access row, record rule or `ir.access`, as read from a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OdooPermission {
    pub xml_id: String,
    pub source: OdooPermissionSource,
    pub name: String,
    /// `model_res_partner` or `base.model_res_partner`.
    pub model_reference: String,
    /// External identifiers of the groups; none means everyone (access
    /// rows) or a global rule / restriction.
    pub group_references: Vec<String>,
    /// Crisol operations.
    pub operations: Vec<String>,
    /// The Python domain, for rules and `ir.access`.
    pub domain: Option<String>,
    pub active: bool,
}

impl OdooPermission {
    /// Crisol operations of Odoo's read, write, create and unlink flags.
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

    /// Crisol operations of an Odoo 20 operation (`crud`, `r`, `cu`...).
    pub(crate) fn operations_of_letters(letters: &str) -> Vec<String> {
        Self::operations_of(
            letters.contains('r'),
            letters.contains('u'),
            letters.contains('c'),
            letters.contains('d'),
        )
    }
}
