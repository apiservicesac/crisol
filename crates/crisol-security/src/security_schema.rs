use crate::{FieldPermission, Grant, Session};

pub struct SecuritySchema;

impl SecuritySchema {
    pub(crate) const USERS: &'static str = "res_users";
    pub(crate) const USERS_LOG: &'static str = "res_users_log";
    pub(crate) const PARTNERS: &'static str = "res_partner";
    pub(crate) const USER_GROUPS: &'static str = "res_groups_users_rel";
    pub(crate) const IMPLIED_GROUPS: &'static str = "res_groups_implied_rel";
    pub(crate) const USER_COMPANIES: &'static str = "res_company_users_rel";

    pub const CONTRACT: [(&'static str, &'static [&'static str]); 9] = [
        (
            Self::USERS,
            &[
                "id",
                "login",
                "company_id",
                "partner_id",
                "active",
                "login_date",
            ],
        ),
        (
            Self::USERS_LOG,
            &["create_uid", "create_date", "write_uid", "write_date"],
        ),
        (Self::PARTNERS, &["id", "name", "lang", "tz"]),
        (Self::USER_GROUPS, &["uid", "gid"]),
        (Self::IMPLIED_GROUPS, &["gid", "hid"]),
        (Self::USER_COMPANIES, &["user_id", "company_id"]),
        (Session::TABLE, &["user_id"]),
        (Grant::TABLE, &["group_id", "user_id"]),
        (FieldPermission::TABLE, &["group_id", "user_id"]),
    ];
}
