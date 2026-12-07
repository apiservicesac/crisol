use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `ir.ui.view.type`: the root element of the architecture when it is a
/// view (`list`, `form`, `kanban`, `search`), `qweb` for a QWeb template
/// (root `<t t-name>`); extensions, whose root is an `xpath` or `data`,
/// have none.
pub struct ViewType;

impl ViewType {
    pub const TYPES: [&'static str; 4] = ["list", "form", "kanban", "search"];
    pub const QWEB: &'static str = "qweb";
    pub const QWEB_ROOT: &'static str = "t";

    pub fn root_name(arch: &str) -> Option<&str> {
        let mut rest = arch;
        loop {
            let start = rest.find('<')?;
            rest = &rest[start + 1..];
            if rest.starts_with('?') || rest.starts_with('!') {
                continue;
            }
            let end = rest
                .find(|character: char| {
                    character.is_whitespace() || character == '>' || character == '/'
                })
                .unwrap_or(rest.len());
            return Some(&rest[..end]);
        }
    }
}

impl FieldComputer for ViewType {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get("arch_db")
            .and_then(Value::as_text)
            .and_then(Self::root_name)
            .and_then(|root| match root {
                Self::QWEB_ROOT => Some(Self::QWEB),
                root if Self::TYPES.contains(&root) => Some(root),
                _ => None,
            })
            .map_or(Value::Null, Value::from))
    }
}
