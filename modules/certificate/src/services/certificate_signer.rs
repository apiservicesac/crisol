use crisol_core::{CodeTerm, Value};
use crisol_orm::{Environment, OrmError};

use super::{CertificateReader, KeyReader, KeySigner, SignatureHash};
use crate::CertificateModule;
use crate::models::{Certificate, CertificateKey};

pub struct CertificateSigner;

impl CertificateSigner {
    pub const NO_PRIVATE_KEY: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "The certificate has no usable private key.",
        file!(),
    );
    pub const NO_MESSAGE: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "Give the message to sign in base64.",
        file!(),
    );
    pub const UNKNOWN_HASH: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "The hash must be sha256, sha384 or sha512.",
        file!(),
    );
    pub const ONE_CERTIFICATE: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "Sign with one certificate at a time.",
        file!(),
    );

    pub async fn sign(
        environment: &mut Environment,
        certificate: i64,
        hash: SignatureHash,
        message: &[u8],
    ) -> Result<Vec<u8>, OrmError> {
        let key = environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(Certificate::NAME, vec![certificate])
                    .read(environment, &["private_key_id"])
                    .await?;
                let Some(key) = rows
                    .first()
                    .and_then(|row| row.get("private_key_id"))
                    .and_then(Value::as_integer)
                else {
                    return Ok(None);
                };
                Self::content(environment, CertificateKey::NAME, key).await
            })
            .await?;
        let Some(der) = key
            .and_then(|content| KeyReader::read(&content).ok())
            .filter(|parsed| !parsed.public)
            .map(|parsed| parsed.der)
        else {
            return Err(environment.user_error(Self::NO_PRIVATE_KEY));
        };
        KeySigner::sign(&der, hash, message).map_err(|term| environment.user_error(term))
    }

    pub async fn certificate_der(
        environment: &mut Environment,
        certificate: i64,
    ) -> Result<Vec<u8>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Certificate::NAME, vec![certificate])
                    .read(environment, &["pkcs12_password"])
                    .await
            })
            .await?;
        let password = rows
            .first()
            .and_then(|row| row.get("pkcs12_password"))
            .and_then(Value::as_text)
            .map(str::to_owned);
        let content = environment
            .as_superuser(async |environment| {
                Self::content(environment, Certificate::NAME, certificate).await
            })
            .await?
            .unwrap_or_default();
        CertificateReader::read(&content, password.as_deref())
            .map(|parsed| parsed.der)
            .map_err(|term| environment.user_error(term))
    }

    pub(crate) async fn content(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<Option<Vec<u8>>, OrmError> {
        let rows = environment
            .browse(model, vec![id])
            .read(environment, &["content"])
            .await?;
        match rows.first().and_then(|row| row.get("content")) {
            Some(Value::Bytes(bytes)) => Ok(Some(bytes.clone())),
            Some(Value::Text(reference)) => match environment.services().attachment_store.clone() {
                Some(store) => Ok(Some(store.load(reference).await?)),
                None => Ok(None),
            },
            _ => Ok(None),
        }
    }
}
