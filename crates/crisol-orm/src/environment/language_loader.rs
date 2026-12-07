use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

/// Loads the translated terms of the installed modules for languages that
/// were just turned on (Odoo's `res.lang._activate_lang`): the server and
/// the workers give environments the loader built over their translation
/// files.
pub trait LanguageLoader: Send + Sync {
    fn load<'a>(
        &'a self,
        environment: &'a mut Environment,
        codes: &'a [String],
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
