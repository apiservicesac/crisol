use crisol_orm::OrmError;
use crisol_orm::sql::{SqlIdentifier, SqlParameters};

use crate::{Session, SessionToken};

pub struct SessionQuery {
    digest: String,
}

impl SessionQuery {
    pub const ALIAS: &'static str = "session";

    pub(crate) fn new(token: &SessionToken) -> Self {
        Self {
            digest: token.digest(),
        }
    }

    pub fn live_session(&self, parameters: &mut SqlParameters) -> Result<String, OrmError> {
        let digest = parameters.push_text(&self.digest);
        let sessions = SqlIdentifier::quote(Session::TABLE)?;
        let alias = SqlIdentifier::quote(Self::ALIAS)?;
        Ok(format!(
            "{alias} AS ( \
                 SELECT s.\"id\", s.\"user_id\" FROM {sessions} s \
                 WHERE s.\"token_hash\" = {digest} AND s.\"expires_at\" > now() \
                   AND s.\"second_factor_pending\" IS NOT TRUE \
                 LIMIT 1)"
        ))
    }
}
