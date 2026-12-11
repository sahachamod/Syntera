use crate::{CryptoError, Result};

use ed25519_dalek::{Signer as DalekSigner, SigningKey, Verifier, VerifyingKey};
use hmac::{Hmac, Mac};
use rand::rngs::OsRng;
use sha2::Sha256;

pub struct Signer;

impl Signer {
    pub fn generate_keypair() -> (SigningKey, VerifyingKey) {
        let signing_key = SigningKey::generate(&mut OsRng);
        let verifying_key = signing_key.verifying_key();
        (signing_key, verifying_key)
    }

    pub fn sign(message: &[u8], key: &SigningKey) -> ed25519_dalek::Signature {
        key.sign(message)
    }

    pub fn verify(
        message: &[u8],
        signature: &ed25519_dalek::Signature,
        key: &VerifyingKey,
    ) -> Result<bool> {
        Ok(key.verify(message, signature).is_ok())
    }

    pub fn signing_key_from_bytes(bytes: &[u8; 32]) -> SigningKey {
        SigningKey::from_bytes(bytes)
    }

    pub fn verifying_key_from_bytes(bytes: &[u8; 32]) -> Result<VerifyingKey> {
        VerifyingKey::from_bytes(bytes).map_err(|e| CryptoError::SigningError(e.to_string()))
    }
}

pub struct HmacSha256;

impl HmacSha256 {
    pub fn sign(message: &[u8], key: &[u8]) -> Vec<u8> {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
        mac.update(message);
        mac.finalize().into_bytes().to_vec()
    }

    pub fn verify(message: &[u8], signature: &[u8], key: &[u8]) -> bool {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
        mac.update(message);
        mac.verify_slice(signature).is_ok()
    }
}
