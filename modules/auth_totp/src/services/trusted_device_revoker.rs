use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_module_base::models::User;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::TrustedDevices;

/// A new password forgets the user's trusted browsers (Odoo's
/// `change_password` override in `auth_totp`).
pub struct TrustedDeviceRevoker;

impl TrustedDeviceRevoker {
    pub const PASSWORD_FIELD: &'static str = "password_hash";
}

impl RecordObserver for TrustedDeviceRevoker {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name == User::NAME
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        let _ = schema;
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, ids);
        Box::pin(async { Ok(()) })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = model;
        Box::pin(async move {
            if !values.contains(Self::PASSWORD_FIELD) {
                return Ok(());
            }
            let ids: Vec<i64> = previous
                .iter()
                .filter_map(|record| record.get("id").and_then(Value::as_integer))
                .collect();
            TrustedDevices::revoke(environment, &ids).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, ids);
        Box::pin(async { Ok(()) })
    }
}
