use std::future::Future;
use std::pin::Pin;

use crisol_core::{FieldKind, FieldValues, Value};

use super::{Operation, RecordGuard};
use crate::{Environment, OrmError};

/// One2many children written with their parent (`line_ids` in a create or
/// a write) are created by the ORM in sudo; when access is enforced they
/// are checked first as the user's own creates of their model would be:
/// the comodel's `create` operation and its field access, at any depth.
pub(crate) struct NestedWriteGuard;

impl NestedWriteGuard {
    pub(crate) fn check<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        values: &'a FieldValues,
    ) -> Pin<Box<dyn Future<Output = Result<(), OrmError>> + Send + 'a>> {
        Box::pin(async move {
            if !environment.enforces_access() {
                return Ok(());
            }
            let registry = environment.registry().clone();
            let schema = registry.model(model)?;
            for (field_name, value) in values.iter() {
                let Value::Children(children) = value else {
                    continue;
                };
                let Ok(FieldKind::One2many { comodel, .. }) =
                    schema.field(field_name).map(|field| &field.kind)
                else {
                    continue;
                };
                RecordGuard::rules(environment, comodel, &[Operation::CREATE]).await?;
                let field_access = environment.field_access(comodel).await?;
                for child in children {
                    if let Some(field_access) = &field_access {
                        field_access.ensure_writable(child)?;
                    }
                    Self::check(environment, comodel, child).await?;
                }
            }
            Ok(())
        })
    }
}
