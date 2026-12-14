use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use crisol_core::typed::{Binary, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::Company;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::CertificateKey;
use crate::services::{CertificateSigner, SignatureHash};

#[model(
    name = "certificate.certificate",
    description = "Certificate",
    order = "date_end desc, id"
)]
pub struct Certificate {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(
        string = "Certificate",
        required,
        help = "A certificate in DER or PEM, or a PKCS#12 file (.pfx, .p12) with its private key"
    )]
    pub content: Option<Binary>,
    #[field(
        string = "Certificate Password",
        help = "The password of a PKCS#12 file"
    )]
    pub pkcs12_password: Option<String>,
    #[field(string = "Private Key", on_delete = "set_null")]
    pub private_key_id: Option<Many2one<CertificateKey>>,
    #[field(string = "Public Key", on_delete = "set_null")]
    pub public_key_id: Option<Many2one<CertificateKey>>,
    #[field(string = "Certificate scope", selection = [("general", "General")], default = "general")]
    pub scope: Option<String>,
    #[field(
        string = "Original certificate format",
        selection = [("der", "DER"), ("pem", "PEM"), ("pkcs12", "PKCS12")],
        readonly
    )]
    pub content_format: Option<String>,
    #[field(string = "Available date", readonly)]
    pub date_start: Option<DateTime<Utc>>,
    #[field(string = "Expiration date", readonly)]
    pub date_end: Option<DateTime<Utc>>,
    #[field(string = "Serial number", readonly)]
    pub serial_number: Option<String>,
    #[field(string = "Subject common name", readonly)]
    pub subject_common_name: Option<String>,
    #[field(string = "Loading error", readonly)]
    pub loading_error: Option<String>,
    #[field(string = "Valid", compute = "compute_is_valid", depends = ["date_start", "date_end", "loading_error"])]
    pub is_valid: bool,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
}

#[methods]
impl Certificate {
    #[api(private)]
    async fn compute_is_valid(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records);
        let now = Utc::now();
        let moment = |row: &Json, name: &str| {
            row.get(name).and_then(Json::as_str).and_then(|text| {
                DateTime::parse_from_rfc3339(text).ok().or_else(|| {
                    chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S")
                        .ok()
                        .map(|naive| naive.and_utc().fixed_offset())
                })
            })
        };
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|row| {
                    let loaded = row
                        .get("loading_error")
                        .is_none_or(|error| error.is_null() || error == &Json::Bool(false));
                    let started = moment(row, "date_start").is_some_and(|start| start <= now);
                    let running = moment(row, "date_end").is_some_and(|end| now <= end);
                    json!(loaded && started && running)
                })
                .collect(),
        ))
    }

    #[api(
        read,
        description = "Signs a base64 message with the certificate's private key and answers the base64 signature"
    )]
    async fn sign(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let [certificate] = records.ids() else {
            return Err(environment.user_error(CertificateSigner::ONE_CERTIFICATE));
        };
        let certificate = *certificate;
        records.read(environment, &["private_key_id"]).await?;
        let message = arguments
            .get("message")
            .and_then(Json::as_str)
            .and_then(|text| STANDARD.decode(text).ok())
            .ok_or_else(|| environment.user_error(CertificateSigner::NO_MESSAGE))?;
        let hash = SignatureHash::parse(
            arguments
                .get("hash")
                .and_then(Json::as_str)
                .unwrap_or("sha256"),
        )
        .ok_or_else(|| environment.user_error(CertificateSigner::UNKNOWN_HASH))?;
        let signature = CertificateSigner::sign(environment, certificate, hash, &message).await?;
        Ok(json!(STANDARD.encode(signature)))
    }
}
