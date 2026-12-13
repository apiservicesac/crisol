use std::collections::HashMap;

use crisol_core::{BoxFuture, FieldValues};

use crate::{Environment, OrmError};

pub trait AttachmentExtension: Send + Sync {
    fn uploaded<'a>(
        &'a self,
        environment: &'a mut Environment,
        values: &'a mut FieldValues,
        target: Option<(&'a str, i64)>,
        form: &'a HashMap<String, String>,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    fn shared<'a>(
        &'a self,
        environment: &'a mut Environment,
        attachment_id: i64,
        token: &'a str,
    ) -> BoxFuture<'a, Result<bool, OrmError>>;
}
