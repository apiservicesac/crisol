use crisol_core::BoxFuture;
use crisol_orm::{Environment, ModuleMigration, OrmError};

use crate::services::UserSettingsCreator;

/// 0.2.0: `res.users.settings` appeared. The users of the database get
/// theirs, as the users created from now on do.
pub struct CreateUserSettings;

impl ModuleMigration for CreateUserSettings {
    fn version(&self) -> &str {
        "0.2.0"
    }

    fn post<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(UserSettingsCreator::create_missing(environment))
    }
}
