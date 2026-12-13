use crisol_core::ExternalIdentifier;

pub struct BaseGroups;

impl BaseGroups {
    pub const INTERNAL_USER: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_user");
    pub const SYSTEM: ExternalIdentifier = ExternalIdentifier::from_static("base.group_system");
    pub const ACCESS_RIGHTS: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_erp_manager");
    pub const TECHNICAL_FEATURES: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_no_one");
}
