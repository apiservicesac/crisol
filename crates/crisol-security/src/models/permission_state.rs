use crisol_macros::model;
use crisol_orm::OrmError;
use crisol_orm::sql::SqlIdentifier;

#[model(name = "crisol.permission.state", description = "Permission state")]
pub struct PermissionState {
    pub id: i64,
    #[field(
        string = "Generation",
        help = "Grows with every change of permissions",
        default = 0
    )]
    pub generation: i64,
}

impl PermissionState {
    pub fn current_generation() -> Result<String, OrmError> {
        let table = SqlIdentifier::quote(Self::TABLE)?;
        Ok(format!(
            "COALESCE((SELECT max(\"generation\") FROM {table}), 0)"
        ))
    }
}
