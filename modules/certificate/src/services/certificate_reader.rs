use chrono::{DateTime, Utc};
use crisol_core::CodeTerm;
use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use x509_parser::certificate::X509Certificate;
use x509_parser::pem::Pem;
use x509_parser::prelude::FromDer;

use super::ParsedCertificate;
use crate::CertificateModule;

pub struct CertificateReader;

impl CertificateReader {
    pub const DER: &'static str = "der";
    pub const PEM: &'static str = "pem";
    pub const PKCS12: &'static str = "pkcs12";
    const PEM_MARKER: &'static [u8] = b"-----BEGIN";
    const PEM_CERTIFICATE: &'static str = "CERTIFICATE";

    pub const UNREADABLE: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "This certificate could not be loaded. Either the content or the password is erroneous.",
        file!(),
    );
    pub const NO_CERTIFICATE: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "The file holds no certificate.",
        file!(),
    );

    pub fn read(content: &[u8], password: Option<&str>) -> Result<ParsedCertificate, CodeTerm> {
        if content.starts_with(Self::PEM_MARKER) {
            let der = Pem::iter_from_buffer(content)
                .filter_map(Result::ok)
                .find(|pem| pem.label == Self::PEM_CERTIFICATE)
                .map(|pem| pem.contents)
                .ok_or(Self::NO_CERTIFICATE)?;
            return Self::describe(Self::PEM, der, None);
        }
        if X509Certificate::from_der(content).is_ok() {
            return Self::describe(Self::DER, content.to_vec(), None);
        }
        let store = KeyStore::from_pkcs12(
            content,
            password.unwrap_or_default(),
            Pkcs12ImportPolicy::Relaxed,
        )
        .map_err(|_| Self::UNREADABLE)?;
        let (_, chain) = store.private_key_chain().ok_or(Self::NO_CERTIFICATE)?;
        let leaf = chain.certs().first().ok_or(Self::NO_CERTIFICATE)?;
        Self::describe(
            Self::PKCS12,
            leaf.as_der().to_vec(),
            Some(chain.key().as_der().to_vec()),
        )
    }

    fn describe(
        content_format: &'static str,
        der: Vec<u8>,
        private_key: Option<Vec<u8>>,
    ) -> Result<ParsedCertificate, CodeTerm> {
        let (_, certificate) = X509Certificate::from_der(&der).map_err(|_| Self::UNREADABLE)?;
        let validity = certificate.validity();
        let date_start = DateTime::<Utc>::from_timestamp(validity.not_before.timestamp(), 0)
            .ok_or(Self::UNREADABLE)?;
        let date_end = DateTime::<Utc>::from_timestamp(validity.not_after.timestamp(), 0)
            .ok_or(Self::UNREADABLE)?;
        let serial_number = certificate.serial.to_string();
        let subject_common_name = certificate
            .subject()
            .iter_common_name()
            .next()
            .and_then(|name| name.as_str().ok())
            .unwrap_or_default()
            .to_owned();
        Ok(ParsedCertificate {
            content_format,
            der,
            private_key,
            date_start,
            date_end,
            serial_number,
            subject_common_name,
        })
    }
}
