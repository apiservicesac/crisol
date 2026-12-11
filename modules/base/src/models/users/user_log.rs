use crisol_macros::model;

#[model(name = "res.users.log", description = "Users Log", order = "id desc")]
pub struct UserLog {
    pub id: i64,
}
