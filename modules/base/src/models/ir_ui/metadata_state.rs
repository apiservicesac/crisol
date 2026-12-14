use crisol_macros::model;
use crisol_orm::OrmError;
use crisol_orm::sql::SqlIdentifier;

#[model(name = "crisol.metadata.state", description = "Metadata state")]
pub struct MetadataState {
    pub id: i64,
    #[field(
        string = "Generation",
        help = "Grows with every change of the views, fields, menus, actions, languages or favorites",
        default = 0
    )]
    pub generation: i64,
}

impl MetadataState {
    pub fn current_generation() -> Result<String, OrmError> {
        let table = SqlIdentifier::quote(Self::TABLE)?;
        let generation_column = SqlIdentifier::quote(Self::FIELD_GENERATION)?;
        Ok(format!(
            "COALESCE((SELECT max({generation_column}) FROM {table}), 0)"
        ))
    }
}
