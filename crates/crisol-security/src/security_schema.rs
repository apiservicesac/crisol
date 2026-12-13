use crate::{FieldPermission, Grant, Session};

pub struct SecuritySchema;

impl SecuritySchema {
    pub const CONTRACT: [(&'static str, &'static [&'static str]); 3] = [
        (Session::TABLE, &["user_id"]),
        (Grant::TABLE, &["group_id", "user_id"]),
        (FieldPermission::TABLE, &["group_id", "user_id"]),
    ];
}
