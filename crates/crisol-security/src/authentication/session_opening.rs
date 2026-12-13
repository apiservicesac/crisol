use crate::{ClientDescription, SessionToken};

pub struct SessionOpening<'a> {
    pub user_id: i64,
    pub token: &'a SessionToken,
    pub client: &'a ClientDescription,
    pub base_url: Option<&'a str>,
}
