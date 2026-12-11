use crate::{CryptoError, Result};

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm as AesGcm, Nonce as AesNonce,
};
use chacha20poly1305::{ChaCha20Poly1305, Nonce as ChaChaNonce};
use rand::RngCore;

const KEY_LENGTH: usize = 32;
const AES_NONCE_LENGTH: usize = 12;
const CHACHA_NONCE_LENGTH: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EncryptionAlgorithm {
    Aes256Gcm,
    ChaCha20Poly1305,
}

impl Default for EncryptionAlgorithm {
    fn default() -> Self {
        Self::Aes256Gcm
    }
}

#[derive(Debug, Clone)]
pub struct Encryptor {
    algorithm: EncryptionAlgorithm,
}

impl Default for Encryptor {
    fn default() -> Self {
        Self {
            algorithm: EncryptionAlgorithm::default(),
        }
    }
}

impl Encryptor {
    pub fn new(algorithm: EncryptionAlgorithm) -> Self {
        Self { algorithm }
    }

    pub fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        Self::validate_key(key)?;
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => self.encrypt_aes(plaintext, key),
            EncryptionAlgorithm::ChaCha20Poly1305 => self.encrypt_chacha(plaintext, key),
        }
    }

    pub fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        Self::validate_key(key)?;
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => self.decrypt_aes(ciphertext, key),
            EncryptionAlgorithm::ChaCha20Poly1305 => self.decrypt_chacha(ciphertext, key),
        }
    }

    pub fn generate_key() -> Vec<u8> {
        let mut key = vec![0u8; KEY_LENGTH];
        rand::thread_rng().fill_bytes(&mut key);
        key
    }

    fn validate_key(key: &[u8]) -> Result<()> {
        if key.len() != KEY_LENGTH {
            return Err(CryptoError::InvalidKeyLength {
                expected: KEY_LENGTH,
                got: key.len(),
            });
        }
        Ok(())
    }

    fn encrypt_aes(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        let cipher = AesGcm::new_from_slice(key).map_err(|e| CryptoError::EncryptionError(e.to_string()))?;
        let mut nonce_bytes = [0u8; AES_NONCE_LENGTH];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = AesNonce::from_slice(&nonce_bytes);

        let encrypted = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| CryptoError::EncryptionError(e.to_string()))?;

        let mut result = Vec::with_capacity(AES_NONCE_LENGTH + encrypted.len());
        result.extend_from_slice(&nonce_bytes);
        result.extend_from_slice(&encrypted);
        Ok(result)
    }

    fn decrypt_aes(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < AES_NONCE_LENGTH {
            return Err(CryptoError::InvalidCiphertext("too short for AES-GCM".into()));
        }
        let (nonce_bytes, encrypted) = ciphertext.split_at(AES_NONCE_LENGTH);
        let cipher = AesGcm::new_from_slice(key).map_err(|e| CryptoError::DecryptionError(e.to_string()))?;
        let nonce = AesNonce::from_slice(nonce_bytes);

        cipher
            .decrypt(nonce, encrypted)
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))
    }

    fn encrypt_chacha(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        let cipher =
            ChaCha20Poly1305::new_from_slice(key).map_err(|e| CryptoError::EncryptionError(e.to_string()))?;
        let mut nonce_bytes = [0u8; CHACHA_NONCE_LENGTH];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = ChaChaNonce::from_slice(&nonce_bytes);

        let encrypted = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| CryptoError::EncryptionError(e.to_string()))?;

        let mut result = Vec::with_capacity(CHACHA_NONCE_LENGTH + encrypted.len());
        result.extend_from_slice(&nonce_bytes);
        result.extend_from_slice(&encrypted);
        Ok(result)
    }

    fn decrypt_chacha(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < CHACHA_NONCE_LENGTH {
            return Err(CryptoError::InvalidCiphertext("too short for ChaCha20Poly1305".into()));
        }
        let (nonce_bytes, encrypted) = ciphertext.split_at(CHACHA_NONCE_LENGTH);
        let cipher =
            ChaCha20Poly1305::new_from_slice(key).map_err(|e| CryptoError::DecryptionError(e.to_string()))?;
        let nonce = ChaChaNonce::from_slice(nonce_bytes);

        cipher
            .decrypt(nonce, encrypted)
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))
    }
}
