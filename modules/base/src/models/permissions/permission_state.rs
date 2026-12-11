use crisol_macros::model;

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
