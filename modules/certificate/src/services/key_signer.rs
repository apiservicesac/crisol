use crisol_core::CodeTerm;
use ring::rand::SystemRandom;
use ring::signature::{
    ECDSA_P256_SHA256_ASN1_SIGNING, ECDSA_P384_SHA384_ASN1_SIGNING, EcdsaKeyPair,
    EcdsaSigningAlgorithm, RSA_PKCS1_SHA256, RSA_PKCS1_SHA384, RSA_PKCS1_SHA512, RsaEncoding,
    RsaKeyPair,
};

use crate::CertificateModule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureHash {
    Sha256,
    Sha384,
    Sha512,
}

impl SignatureHash {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "sha256" => Some(Self::Sha256),
            "sha384" => Some(Self::Sha384),
            "sha512" => Some(Self::Sha512),
            _ => None,
        }
    }

    fn rsa(self) -> &'static dyn RsaEncoding {
        match self {
            Self::Sha256 => &RSA_PKCS1_SHA256,
            Self::Sha384 => &RSA_PKCS1_SHA384,
            Self::Sha512 => &RSA_PKCS1_SHA512,
        }
    }

    fn ecdsa(self) -> Option<&'static EcdsaSigningAlgorithm> {
        match self {
            Self::Sha256 => Some(&ECDSA_P256_SHA256_ASN1_SIGNING),
            Self::Sha384 => Some(&ECDSA_P384_SHA384_ASN1_SIGNING),
            Self::Sha512 => None,
        }
    }
}

pub struct KeySigner;

impl KeySigner {
    pub const CANNOT_SIGN: CodeTerm = CodeTerm::new(
        CertificateModule::NAME,
        "This key cannot sign with the requested hash.",
        file!(),
    );

    pub fn can_sign(der: &[u8]) -> bool {
        Self::rsa(der).is_some()
            || [
                &ECDSA_P256_SHA256_ASN1_SIGNING,
                &ECDSA_P384_SHA384_ASN1_SIGNING,
            ]
            .into_iter()
            .any(|algorithm| EcdsaKeyPair::from_pkcs8(algorithm, der, &SystemRandom::new()).is_ok())
    }

    pub fn sign(der: &[u8], hash: SignatureHash, message: &[u8]) -> Result<Vec<u8>, CodeTerm> {
        let random = SystemRandom::new();
        if let Some(pair) = Self::rsa(der) {
            let mut signature = vec![0; pair.public().modulus_len()];
            pair.sign(hash.rsa(), &random, message, &mut signature)
                .map_err(|_| Self::CANNOT_SIGN)?;
            return Ok(signature);
        }
        let algorithm = hash.ecdsa().ok_or(Self::CANNOT_SIGN)?;
        let pair =
            EcdsaKeyPair::from_pkcs8(algorithm, der, &random).map_err(|_| Self::CANNOT_SIGN)?;
        pair.sign(&random, message)
            .map(|signature| signature.as_ref().to_vec())
            .map_err(|_| Self::CANNOT_SIGN)
    }

    fn rsa(der: &[u8]) -> Option<RsaKeyPair> {
        RsaKeyPair::from_pkcs8(der)
            .or_else(|_| RsaKeyPair::from_der(der))
            .ok()
    }
}
