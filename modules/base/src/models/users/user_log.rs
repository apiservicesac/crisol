use crisol_macros::model;

/// `res.users.log`: one row per login; its creator (`create_uid`) is the user
/// who logged in and its creation date the moment.
#[model(
    name = "res.users.log",
    description = "Users Log",
    order = "id desc",
    unaudited
)]
pub struct UserLog {
    pub id: i64,
}
