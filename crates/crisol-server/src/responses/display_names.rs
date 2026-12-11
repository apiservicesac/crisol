use std::collections::HashMap;

use crisol_orm::{Environment, OrmError};

pub(crate) struct DisplayNames;

impl DisplayNames {
    pub(crate) async fn resolve(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        environment.display_names(model, ids).await
    }
}
