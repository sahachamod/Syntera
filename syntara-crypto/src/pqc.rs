use crate::{CryptoError, Result};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use pqcrypto_dilithium::dilithium5;
use pqcrypto_kyber::kyber1024;
use pqcrypto_traits::kem::{
    Ciphertext as KemCiphertext, PublicKey as KemPublicKey, SecretKey as KemSecretKey,
    SharedSecret as KemSharedSecret,
};
use pqcrypto_traits::sign::{
    DetachedSignature, PublicKey as SignPublicKey, SecretKey as SignSecretKey,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct KemPublicKeyWrapper(#[serde(with = "base64_serde")] Vec<u8>);

pub struct KemSecretKeyWrapper(Vec<u8>);

#[derive(Clone, Serialize, Deserialize)]
pub struct KemCiphertextWrapper(#[serde(with = "base64_serde")] Vec<u8>);

#[derive(Clone)]
pub struct KemSharedSecretWrapper(Vec<u8>);

#[derive(Clone, Serialize, Deserialize)]
pub struct SignPublicKeyWrapper(#[serde(with = "base64_serde")] Vec<u8>);

pub struct SignSecretKeyWrapper(Vec<u8>);

#[derive(Clone, Serialize, Deserialize)]
pub struct PqcSignature(#[serde(with = "base64_serde")] Vec<u8>);

impl Drop for KemSecretKeyWrapper {
    fn drop(&mut self) {
        self.0.iter_mut().for_each(|b| *b = 0);
    }
}

impl Drop for KemSharedSecretWrapper {
    fn drop(&mut self) {
        self.0.iter_mut().for_each(|b| *b = 0);
    }
}

impl Drop for SignSecretKeyWrapper {
    fn drop(&mut self) {
        self.0.iter_mut().for_each(|b| *b = 0);
    }
}

impl KemPublicKeyWrapper {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn to_base64(&self) -> String {
        BASE64.encode(&self.0)
    }

    pub fn from_base64(s: &str) -> Result<Self> {
        let bytes = BASE64
            .decode(s)
            .map_err(|e| CryptoError::PqcError(e.to_string()))?;
        Ok(Self(bytes))
    }
}

impl KemSharedSecretWrapper {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl PqcSignature {
    pub fn to_base64(&self) -> String {
        BASE64.encode(&self.0)
    }

    pub fn from_base64(s: &str) -> Result<Self> {
        let bytes = BASE64
            .decode(s)
            .map_err(|e| CryptoError::PqcError(e.to_string()))?;
        Ok(Self(bytes))
    }
}

pub struct PqcKem;

impl PqcKem {
    pub fn generate_keypair() -> (KemPublicKeyWrapper, KemSecretKeyWrapper) {
        let (pk, sk) = kyber1024::keypair();
        (
            KemPublicKeyWrapper(pk.as_bytes().to_vec()),
            KemSecretKeyWrapper(sk.as_bytes().to_vec()),
        )
    }

    pub fn encapsulate(
        pk: &KemPublicKeyWrapper,
    ) -> Result<(KemSharedSecretWrapper, KemCiphertextWrapper)> {
        let public_key = kyber1024::PublicKey::from_bytes(&pk.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid public key: {e}")))?;
        let (ss, ct) = kyber1024::encapsulate(&public_key);
        Ok((
            KemSharedSecretWrapper(ss.as_bytes().to_vec()),
            KemCiphertextWrapper(ct.as_bytes().to_vec()),
        ))
    }

    pub fn decapsulate(
        sk: &KemSecretKeyWrapper,
        ct: &KemCiphertextWrapper,
    ) -> Result<KemSharedSecretWrapper> {
        let secret_key = kyber1024::SecretKey::from_bytes(&sk.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid secret key: {e}")))?;
        let ciphertext = kyber1024::Ciphertext::from_bytes(&ct.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid ciphertext: {e}")))?;
        let ss = kyber1024::decapsulate(&ciphertext, &secret_key);
        Ok(KemSharedSecretWrapper(ss.as_bytes().to_vec()))
    }
}

pub struct PqcSigner;

impl PqcSigner {
    pub fn generate_keypair() -> (SignPublicKeyWrapper, SignSecretKeyWrapper) {
        let (pk, sk) = dilithium5::keypair();
        (
            SignPublicKeyWrapper(pk.as_bytes().to_vec()),
            SignSecretKeyWrapper(sk.as_bytes().to_vec()),
        )
    }

    pub fn sign(message: &[u8], sk: &SignSecretKeyWrapper) -> Result<PqcSignature> {
        let secret_key = dilithium5::SecretKey::from_bytes(&sk.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid secret key: {e}")))?;
        let signed = dilithium5::detached_sign(message, &secret_key);
        Ok(PqcSignature(signed.as_bytes().to_vec()))
    }

    pub fn verify(
        message: &[u8],
        signature: &PqcSignature,
        pk: &SignPublicKeyWrapper,
    ) -> Result<bool> {
        let public_key = dilithium5::PublicKey::from_bytes(&pk.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid public key: {e}")))?;
        let sig = dilithium5::DetachedSignature::from_bytes(&signature.0)
            .map_err(|e| CryptoError::PqcError(format!("invalid signature: {e}")))?;
        Ok(dilithium5::verify_detached_signature(&sig, message, &public_key).is_ok())
    }
}

mod base64_serde {
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        bytes: &[u8],
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&BASE64.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Vec<u8>, D::Error> {
        let s = String::deserialize(deserializer)?;
        BASE64.decode(&s).map_err(serde::de::Error::custom)
    }
}
