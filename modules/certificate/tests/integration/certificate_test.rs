use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_certificate::CertificateModule;
use crisol_module_certificate::services::{CertificateSigner, SignatureHash};
use crisol_orm::{DiskAttachmentStore, Environment};
use crisol_testkit::TestDatabase;
use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
use serde_json::json;
use x509_parser::prelude::{FromDer, X509Certificate};

const AES_PFX: &[u8] = include_bytes!("../fixtures/test-aes.pfx");
const LEGACY_PFX: &[u8] = include_bytes!("../fixtures/test-legacy.pfx");
const CERTIFICATE_PEM: &[u8] = include_bytes!("../fixtures/test-certificate.pem");
const CERTIFICATE_DER: &[u8] = include_bytes!("../fixtures/test-certificate.der");
const PRIVATE_KEY: &[u8] = include_bytes!("../fixtures/test-key.pem");
const PUBLIC_KEY: &[u8] = include_bytes!("../fixtures/test-public.pem");
const PASSWORD: &str = "crisol-test";

async fn database(label: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(label, &[&BaseModule, &CertificateModule]).await;
    let store = Arc::new(DiskAttachmentStore::new(
        std::env::temp_dir().join(format!("crisol-{label}-{}", std::process::id())),
    ));
    let environment = database
        .company_environment()
        .await
        .with_services(|services| services.with_attachment_store(store));
    (database, environment)
}

async fn upload(
    environment: &mut Environment,
    content: &[u8],
    password: Option<&str>,
) -> FieldValues {
    let mut values = FieldValues::new()
        .with("name", "Firma")
        .with("content", Value::Bytes(content.to_vec()));
    if let Some(password) = password {
        values = values.with("pkcs12_password", password);
    }
    let id = environment
        .create("certificate.certificate", vec![values])
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("certificate.certificate", vec![id])
        .read(
            environment,
            &[
                "content_format",
                "subject_common_name",
                "serial_number",
                "loading_error",
                "private_key_id",
                "is_valid",
            ],
        )
        .await
        .unwrap()
        .remove(0)
}

fn verify(signature: &[u8], message: &[u8]) {
    let (_, certificate) = X509Certificate::from_der(CERTIFICATE_DER).unwrap();
    let public_key = certificate.public_key().subject_public_key.data.to_vec();
    UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, public_key)
        .verify(message, signature)
        .expect("the signature matches the certificate");
}

#[tokio::test]
async fn pkcs12_files_bring_their_private_key_and_sign() {
    let (_database, mut environment) = database("certificate_pkcs12").await;
    for content in [AES_PFX, LEGACY_PFX] {
        let loaded = upload(&mut environment, content, Some(PASSWORD)).await;
        assert_eq!(loaded.get("content_format"), Some(&Value::from("pkcs12")));
        assert_eq!(
            loaded.get("subject_common_name"),
            Some(&Value::from("Crisol Test Signer"))
        );
        assert_eq!(loaded.get("serial_number"), Some(&Value::from("4660")));
        assert_eq!(loaded.get("is_valid"), Some(&Value::Boolean(true)));
        assert!(
            loaded
                .get("private_key_id")
                .and_then(Value::as_integer)
                .is_some(),
            "the key comes out of the file"
        );

        let id = loaded.get("id").and_then(Value::as_integer).unwrap();
        let message = b"<Invoice>F001-1</Invoice>";
        let signature =
            CertificateSigner::sign(&mut environment, id, SignatureHash::Sha256, message)
                .await
                .unwrap();
        verify(&signature, message);
        let answer = environment
            .browse("certificate.certificate", vec![id])
            .call(
                &mut environment,
                "sign",
                json!({"message": STANDARD.encode(message)}),
            )
            .await
            .unwrap();
        verify(&STANDARD.decode(answer.as_str().unwrap()).unwrap(), message);
        assert_eq!(
            CertificateSigner::certificate_der(&mut environment, id)
                .await
                .unwrap(),
            CERTIFICATE_DER
        );
    }
}

#[tokio::test]
async fn a_wrong_password_is_reported_on_the_certificate() {
    let (_database, mut environment) = database("certificate_password").await;
    let loaded = upload(&mut environment, AES_PFX, Some("wrong")).await;
    assert!(matches!(loaded.get("loading_error"), Some(Value::Text(_))));
    assert_eq!(loaded.get("is_valid"), Some(&Value::Boolean(false)));
    let id = loaded.get("id").and_then(Value::as_integer).unwrap();
    environment
        .browse("certificate.certificate", vec![id])
        .write(
            &mut environment,
            FieldValues::new().with("pkcs12_password", PASSWORD),
        )
        .await
        .unwrap();
    let fixed = environment
        .browse("certificate.certificate", vec![id])
        .read(&mut environment, &["loading_error", "is_valid"])
        .await
        .unwrap();
    assert_eq!(
        fixed[0].get("is_valid"),
        Some(&Value::Boolean(true)),
        "the right password loads it"
    );
}

#[tokio::test]
async fn pem_and_der_certificates_sign_with_a_separate_key() {
    let (_database, mut environment) = database("certificate_pem").await;
    let pem = upload(&mut environment, CERTIFICATE_PEM, None).await;
    let der = upload(&mut environment, CERTIFICATE_DER, None).await;
    assert_eq!(pem.get("content_format"), Some(&Value::from("pem")));
    assert_eq!(der.get("content_format"), Some(&Value::from("der")));
    let id = pem.get("id").and_then(Value::as_integer).unwrap();
    assert!(
        CertificateSigner::sign(&mut environment, id, SignatureHash::Sha256, b"x")
            .await
            .is_err(),
        "no key yet"
    );

    let keys = environment
        .create(
            "certificate.key",
            vec![
                FieldValues::new()
                    .with("name", "Privada")
                    .with("content", Value::Bytes(PRIVATE_KEY.to_vec())),
                FieldValues::new()
                    .with("name", "Pública")
                    .with("content", Value::Bytes(PUBLIC_KEY.to_vec())),
                FieldValues::new()
                    .with("name", "Rota")
                    .with("content", Value::Bytes(b"not a key".to_vec())),
            ],
        )
        .await
        .unwrap()
        .ids()
        .to_vec();
    let rows = environment
        .browse("certificate.key", keys.clone())
        .read(&mut environment, &["public", "loading_error"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("public"), Some(&Value::Boolean(false)));
    assert_eq!(rows[1].get("public"), Some(&Value::Boolean(true)));
    assert!(matches!(rows[2].get("loading_error"), Some(Value::Text(_))));

    environment
        .browse("certificate.certificate", vec![id])
        .write(
            &mut environment,
            FieldValues::new().with("private_key_id", keys[0]),
        )
        .await
        .unwrap();
    let message = b"resumen";
    verify(
        &CertificateSigner::sign(&mut environment, id, SignatureHash::Sha256, message)
            .await
            .unwrap(),
        message,
    );
}
