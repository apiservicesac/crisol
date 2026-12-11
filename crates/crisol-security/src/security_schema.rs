/// The tables of `base` the security SQL reads and writes, with the columns
/// it uses: the contract base's models keep. The kernel cannot depend on
/// base, so its queries name these through here (`SqlIdentifier`), and a
/// test checks every table and column against base's registry: renaming
/// one in base breaks that test, not a login in production.
pub struct SecuritySchema;

impl SecuritySchema {
    pub(crate) const USERS: &'static str = "res_users";
    pub(crate) const USERS_LOG: &'static str = "res_users_log";
    pub(crate) const PARTNERS: &'static str = "res_partner";
    pub(crate) const USER_GROUPS: &'static str = "res_groups_users_rel";
    pub(crate) const IMPLIED_GROUPS: &'static str = "res_groups_implied_rel";
    pub(crate) const USER_COMPANIES: &'static str = "res_company_users_rel";
    pub(crate) const SESSIONS: &'static str = "auth_session";
    pub(crate) const GRANTS: &'static str = "crisol_grant";
    pub(crate) const FIELD_ACCESS: &'static str = "crisol_field_access";
    pub(crate) const PERMISSION_STATE: &'static str = "crisol_permission_state";
    pub(crate) const EXTERNAL_IDENTIFIERS: &'static str = "ir_model_data";

    /// Every table with the columns the security SQL uses.
    pub const CONTRACT: [(&'static str, &'static [&'static str]); 11] = [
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
        (
            Self::SESSIONS,
            &[
                "id",
                "user_id",
                "token_hash",
                "expires_at",
                "second_factor_pending",
            ],
        ),
        (
            Self::GRANTS,
            &[
                "id",
                "name",
                "model",
                "effect",
                "group_id",
                "user_id",
                "operations",
                "scope",
                "related_field",
                "domain",
                "active",
                "write_date",
            ],
        ),
        (
            Self::FIELD_ACCESS,
            &["field", "level", "user_id", "group_id", "active", "model"],
        ),
        (Self::PERMISSION_STATE, &["generation"]),
        (
            Self::EXTERNAL_IDENTIFIERS,
            &["module", "name", "model", "res_id"],
        ),
    ];
}
