use crisol_core::{BoxFuture, CodeTerm, FieldValues, UserMessage, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::{CertificateReader, CertificateSigner, KeyReader};
use crate::CertificateModule;
use crate::models::{Certificate, CertificateKey};

pub struct CertificateLoader;

impl CertificateLoader {
    pub const PRIVATE_KEY_NAME: CodeTerm =
        CodeTerm::new(CertificateModule::NAME, "%s (private key)", file!());
    const CERTIFICATE_INPUTS: [&'static str; 2] = ["content", "pkcs12_password"];
    const KEY_INPUTS: [&'static str; 1] = ["content"];

    async fn load(
        environment: &mut Environment,
        model: &str,
        ids: Vec<i64>,
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                for id in ids {
                    if model == Certificate::NAME {
                        Self::load_certificate(environment, id).await?;
                    } else {
                        Self::load_key(environment, id).await?;
                    }
                }
                Ok(())
            })
            .await
    }

    async fn load_certificate(environment: &mut Environment, id: i64) -> Result<(), OrmError> {
        let rows = environment
            .browse(Certificate::NAME, vec![id])
            .read(
                environment,
                &["name", "pkcs12_password", "private_key_id", "company_id"],
            )
            .await?;
        let Some(row) = rows.first() else {
            return Ok(());
        };
        let password = row
            .get("pkcs12_password")
            .and_then(Value::as_text)
            .map(str::to_owned);
        let content = CertificateSigner::content(environment, Certificate::NAME, id)
            .await?
            .unwrap_or_default();
        let values = match CertificateReader::read(&content, password.as_deref()) {
            Ok(parsed) => {
                let mut values = FieldValues::new()
                    .with("content_format", parsed.content_format)
                    .with(
                        "date_start",
                        Value::from(parsed.date_start.format("%Y-%m-%d %H:%M:%S").to_string()),
                    )
                    .with(
                        "date_end",
                        Value::from(parsed.date_end.format("%Y-%m-%d %H:%M:%S").to_string()),
                    )
                    .with("serial_number", parsed.serial_number.as_str())
                    .with("subject_common_name", parsed.subject_common_name.as_str())
                    .with("loading_error", Value::Null);
                if let Some(private_key) = parsed.private_key
                    && row
                        .get("private_key_id")
                        .and_then(Value::as_integer)
                        .is_none()
                {
                    let name = row
                        .get("name")
                        .and_then(Value::as_text)
                        .unwrap_or_default()
                        .to_owned();
                    let key_name = UserMessage::new(Self::PRIVATE_KEY_NAME)
                        .argument(name)
                        .render(&environment.translate(&Self::PRIVATE_KEY_NAME));
                    let mut key = FieldValues::new()
                        .with("name", key_name.as_str())
                        .with("content", Value::Bytes(private_key));
                    if let Some(company) = row.get("company_id").and_then(Value::as_integer) {
                        key = key.with("company_id", company);
                    }
                    let created = environment.create(CertificateKey::NAME, vec![key]).await?;
                    values = values.with("private_key_id", created.ids()[0]);
                }
                values
            }
            Err(problem) => FieldValues::new()
                .with("content_format", Value::Null)
                .with("date_start", Value::Null)
                .with("date_end", Value::Null)
                .with("serial_number", Value::Null)
                .with("subject_common_name", Value::Null)
                .with("loading_error", environment.translate(&problem).as_str()),
        };
        environment
            .browse(Certificate::NAME, vec![id])
            .write(environment, values)
            .await
    }

    async fn load_key(environment: &mut Environment, id: i64) -> Result<(), OrmError> {
        let content = CertificateSigner::content(environment, CertificateKey::NAME, id)
            .await?
            .unwrap_or_default();
        let values = match KeyReader::read(&content) {
            Ok(parsed) => FieldValues::new()
                .with("public", parsed.public)
                .with("loading_error", Value::Null),
            Err(problem) => FieldValues::new()
                .with("public", false)
                .with("loading_error", environment.translate(&problem).as_str()),
        };
        environment
            .browse(CertificateKey::NAME, vec![id])
            .write(environment, values)
            .await
    }

    fn inputs(model: &str) -> &'static [&'static str] {
        if model == Certificate::NAME {
            &Self::CERTIFICATE_INPUTS
        } else {
            &Self::KEY_INPUTS
        }
    }
}

impl RecordObserver for CertificateLoader {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Certificate::NAME || schema.name() == CertificateKey::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::load(environment, model, ids.to_vec()))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if !Self::inputs(model)
                .iter()
                .any(|field| values.contains(field))
            {
                return Ok(());
            }
            let ids = previous
                .iter()
                .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
                .collect();
            Self::load(environment, model, ids).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
