use crisol_orm::OrmError;
use crisol_orm::sql::{SqlIdentifier, SqlParameters};

use crate::{Session, SessionToken};
use crisol_orm::ModelSchema;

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
        let [
            id_column,
            user_id_column,
            token_hash_column,
            expires_at_column,
            second_factor_pending_column,
        ] = SqlIdentifier::quote_all([
            ModelSchema::ID,
            Session::USER_ID,
            Session::FIELD_TOKEN_HASH,
            Session::FIELD_EXPIRES_AT,
            Session::FIELD_SECOND_FACTOR_PENDING,
        ])?;
        Ok(format!(
            "{alias} AS ( \
                 SELECT s.{id_column}, s.{user_id_column} FROM {sessions} s \
                 WHERE s.{token_hash_column} = {digest} AND s.{expires_at_column} > now() \
                   AND s.{second_factor_pending_column} IS NOT TRUE \
                 LIMIT 1)"
        ))
    }
}
