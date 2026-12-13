use crisol_core::Value;
use crisol_loader::ReflectedField;
use crisol_orm::{Environment, OrmError};

pub(crate) struct ReflectedFieldName;

impl ReflectedFieldName {
    pub(crate) async fn of(
        environment: &mut Environment,
        field: Option<&Value>,
    ) -> Result<Option<String>, OrmError> {
        let Some(id) = field.and_then(Value::as_integer) else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(ReflectedField::NAME, vec![id])
                    .read(environment, &["name"])
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("name"))
            .and_then(Value::as_text)
            .map(str::to_owned))
    }
}
