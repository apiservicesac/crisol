use crisol_core::BoxFuture;
use crisol_orm::Environment;

use crate::{
    ApiKeyHolder, Membership, SecurityError, SessionIdentity, SessionQuery, StoredCredentials,
    UserContext,
};

pub trait IdentityProvider: Send + Sync {
    fn credentials<'a>(
        &'a self,
        environment: &'a mut Environment,
        login: &'a str,
    ) -> BoxFuture<'a, Result<Option<StoredCredentials>, SecurityError>>;

    fn password_hash<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Option<String>, SecurityError>>;

    fn store_password<'a>(
        &'a self,
        environment: &'a mut Environment,
        login: &'a str,
        password_hash: &'a str,
    ) -> BoxFuture<'a, Result<Vec<i64>, SecurityError>>;

    fn record_login<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<(), SecurityError>>;

    fn context<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<UserContext, SecurityError>>;

    fn session_identity<'a>(
        &'a self,
        environment: &'a mut Environment,
        session: &'a SessionQuery,
    ) -> BoxFuture<'a, Result<Option<SessionIdentity>, SecurityError>>;

    fn membership<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Membership, SecurityError>>;

    fn api_key<'a>(
        &'a self,
        environment: &'a mut Environment,
        index: &'a str,
        digest: &'a str,
    ) -> BoxFuture<'a, Result<Option<ApiKeyHolder>, SecurityError>>;
}
