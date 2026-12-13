use std::collections::HashMap;

use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Attachment, AttachmentExtension, Environment, OrmError};
use subtle::ConstantTimeEq;

pub struct AttachmentDetailsExtension;

impl AttachmentDetailsExtension {
    const COMPANY: &'static str = "company_id";
    const DESCRIPTION: &'static str = "description";
    const ACCESS_TOKEN: &'static str = "access_token";

    async fn uploaded(
        environment: &mut Environment,
        values: &mut FieldValues,
        target: Option<(&str, i64)>,
        form: &HashMap<String, String>,
    ) -> Result<(), OrmError> {
        if let Some((model, id)) = target
            && let Some(company_id) = Self::record_company(environment, model, id).await?
        {
            values.insert(Self::COMPANY, Value::Integer(company_id));
        }
        if let Some(description) = form.get(Self::DESCRIPTION) {
            values.insert(Self::DESCRIPTION, Value::from(description.as_str()));
        }
        Ok(())
    }

    async fn record_company(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<Option<i64>, OrmError> {
        let registry = environment.registry().clone();
        let Some(company_field) = registry.model(model)?.company_field() else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, vec![id])
                    .read(environment, &[company_field])
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get(company_field))
            .and_then(Value::as_integer))
    }

    async fn shared(
        environment: &mut Environment,
        attachment_id: i64,
        token: &str,
    ) -> Result<bool, OrmError> {
        let rows = environment
            .browse(Attachment::NAME, vec![attachment_id])
            .read(environment, &[Self::ACCESS_TOKEN])
            .await?;
        let stored = rows
            .first()
            .and_then(|row| row.get(Self::ACCESS_TOKEN))
            .and_then(Value::as_text)
            .unwrap_or_default();
        Ok(!stored.is_empty() && bool::from(stored.as_bytes().ct_eq(token.as_bytes())))
    }
}

impl AttachmentExtension for AttachmentDetailsExtension {
    fn uploaded<'a>(
        &'a self,
        environment: &'a mut Environment,
        values: &'a mut FieldValues,
        target: Option<(&'a str, i64)>,
        form: &'a HashMap<String, String>,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::uploaded(environment, values, target, form))
    }

    fn shared<'a>(
        &'a self,
        environment: &'a mut Environment,
        attachment_id: i64,
        token: &'a str,
    ) -> BoxFuture<'a, Result<bool, OrmError>> {
        Box::pin(Self::shared(environment, attachment_id, token))
    }
}
