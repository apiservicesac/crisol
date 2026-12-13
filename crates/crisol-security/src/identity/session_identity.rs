use crate::Identity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionIdentity {
    pub session_id: i64,
    pub generation: i64,
    pub identity: Identity,
}
