use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{Certificate, CertificateKey};
use crate::services::{
    CertificateLoader, CertificateReader, CertificateSigner, KeyReader, KeySigner,
};

pub struct CertificateModule;

#[module(manifest = "manifest.toml")]
impl Module for CertificateModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(CertificateKey::definition());
        registry.model(Certificate::definition());
        Certificate::register_methods(registry);
        registry.record_observer(Arc::new(CertificateLoader));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        vec![
            CertificateLoader::PRIVATE_KEY_NAME,
            CertificateReader::UNREADABLE,
            CertificateReader::NO_CERTIFICATE,
            KeyReader::UNREADABLE,
            KeyReader::ENCRYPTED,
            KeySigner::CANNOT_SIGN,
            CertificateSigner::NO_PRIVATE_KEY,
            CertificateSigner::NO_MESSAGE,
            CertificateSigner::UNKNOWN_HASH,
            CertificateSigner::ONE_CERTIFICATE,
        ]
    }
}
