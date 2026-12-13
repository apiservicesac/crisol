use crate::UserContext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub user: UserContext,
    pub partner_id: Option<i64>,
}
