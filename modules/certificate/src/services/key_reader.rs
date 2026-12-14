use crisol_core::CodeTerm;
use x509_parser::pem::Pem;

use super::{KeySigner, ParsedKey};
use crate::CertificateModule;

pub struct KeyReader;

impl KeyReader {
    const PRIVATE_LABELS: [&'static str; 2] = ["PRIVATE KEY", "RSA PRIVATE KEY"];
    const PUBLIC_LABEL: &'static str = "PUBLIC KEY";
    const PEM_MARKER: &'static [u8] = b"-----BEGIN";

    pub const UNREADABLE: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "This key could not be loaded: its content is not a key.",
        file!(),
    );
    pub const ENCRYPTED: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "Encrypted keys are not supported; load the key unencrypted or inside a PKCS#12 file.",
        file!(),
    );

    pub fn read(content: &[u8]) -> Result<ParsedKey, CodeTerm> {
        if !content.starts_with(Self::PEM_MARKER) {
            return Self::private(content.to_vec());
        }
        let pem = Pem::iter_from_buffer(content)
            .filter_map(Result::ok)
            .next()
            .ok_or(Self::UNREADABLE)?;
        if pem.label == Self::PUBLIC_LABEL {
            return Ok(ParsedKey {
                der: pem.contents,
                public: true,
            });
        }
        if pem.label.contains("ENCRYPTED") {
            return Err(Self::ENCRYPTED);
        }
        if Self::PRIVATE_LABELS.contains(&pem.label.as_str()) {
            return Self::private(pem.contents);
        }
        Err(Self::UNREADABLE)
    }

    fn private(der: Vec<u8>) -> Result<ParsedKey, CodeTerm> {
        if KeySigner::can_sign(&der) {
            Ok(ParsedKey { der, public: false })
        } else {
            Err(Self::UNREADABLE)
        }
    }
}
