use crisol_core::{CrisolError, FieldKind};
use crisol_orm::sql::SqlIdentifier;
use crisol_orm::{OrmError, Registry};

pub(crate) struct RelationTable {
    pub table: String,
    pub column: String,
    pub comodel_column: String,
}

impl RelationTable {
    pub(crate) fn of(registry: &Registry, model: &str, field_name: &str) -> Result<Self, OrmError> {
        match &registry.model(model)?.field(field_name)?.kind {
            FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } => Ok(Self {
                table: SqlIdentifier::quote(relation)?,
                column: SqlIdentifier::quote(column)?,
                comodel_column: SqlIdentifier::quote(comodel_column)?,
            }),
            _ => Err(
                CrisolError::Internal(format!("{model}.{field_name} is not a many2many")).into(),
            ),
        }
    }
}
