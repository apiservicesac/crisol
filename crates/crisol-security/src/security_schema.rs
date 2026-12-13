use crate::{FieldPermission, Grant, Session};

pub struct SecuritySchema;

impl SecuritySchema {
    pub const CONTRACT: [(&'static str, &'static [&'static str]); 3] = [
        (Session::TABLE, &[Session::USER_ID]),
        (Grant::TABLE, &[Grant::GROUP_ID, Grant::USER_ID]),
        (
            FieldPermission::TABLE,
            &[FieldPermission::GROUP_ID, FieldPermission::USER_ID],
        ),
    ];
}
