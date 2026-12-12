use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};
use crisol_orm::ViewType;

pub struct ViewTypeComputer;

impl ViewTypeComputer {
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

impl FieldComputer for ViewTypeComputer {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get("arch_db")
            .and_then(Value::as_text)
            .and_then(Self::root_name)
            .and_then(|root| match root {
                Self::QWEB_ROOT => Some(ViewType::Qweb),
                root => ViewType::parse(root).filter(|view_type| *view_type != ViewType::Qweb),
            })
            .map_or(Value::Null, Value::from))
    }
}
