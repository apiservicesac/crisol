#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    pub group_ids: Vec<i64>,
    pub partner_id: Option<i64>,
    pub generation: i64,
}
