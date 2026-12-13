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

/// A symmetric AEAD cipher supported by [`Encryptor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum EncryptionAlgorithm {
    #[default]
    Aes256Gcm,
    ChaCha20Poly1305,
}

/// Encrypts and decrypts byte slices with a chosen AEAD algorithm.
///
/// Keys must be exactly 32 bytes (use [`Encryptor::generate_key`] to create one).
/// Output is `nonce || ciphertext`: a random nonce is generated per call and
/// prepended to the ciphertext, so the same plaintext never produces the same
/// output twice and no separate nonce needs to be tracked by the caller.
#[derive(Debug, Clone, Default)]
pub struct Encryptor {
    algorithm: EncryptionAlgorithm,
}

impl Encryptor {
    /// Creates an encryptor for the given algorithm.
    pub fn new(algorithm: EncryptionAlgorithm) -> Self {
        Self { algorithm }
    }

    /// Encrypts `plaintext` with `key`, returning `nonce || ciphertext`.
    ///
    /// `key` must be exactly 32 bytes or this returns
    /// [`CryptoError::InvalidKeyLength`].
    pub fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        Self::validate_key(key)?;
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => self.encrypt_aes(plaintext, key),
            EncryptionAlgorithm::ChaCha20Poly1305 => self.encrypt_chacha(plaintext, key),
        }
    }

    /// Decrypts a `nonce || ciphertext` buffer produced by [`Encryptor::encrypt`]
    /// with the same algorithm and key. Fails if the key is wrong, the data was
    /// tampered with, or the buffer is too short to contain a nonce.
    pub fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        Self::validate_key(key)?;
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => self.decrypt_aes(ciphertext, key),
            EncryptionAlgorithm::ChaCha20Poly1305 => self.decrypt_chacha(ciphertext, key),
        }
    }

    /// Generates a random 32-byte key suitable for [`Encryptor::encrypt`]/[`Encryptor::decrypt`].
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
        let cipher =
            AesGcm::new_from_slice(key).map_err(|e| CryptoError::EncryptionError(e.to_string()))?;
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
            return Err(CryptoError::InvalidCiphertext(
                "too short for AES-GCM".into(),
            ));
        }
        let (nonce_bytes, encrypted) = ciphertext.split_at(AES_NONCE_LENGTH);
        let cipher =
            AesGcm::new_from_slice(key).map_err(|e| CryptoError::DecryptionError(e.to_string()))?;
        let nonce = AesNonce::from_slice(nonce_bytes);

        cipher
            .decrypt(nonce, encrypted)
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))
    }

    fn encrypt_chacha(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        let cipher = ChaCha20Poly1305::new_from_slice(key)
            .map_err(|e| CryptoError::EncryptionError(e.to_string()))?;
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
            return Err(CryptoError::InvalidCiphertext(
                "too short for ChaCha20Poly1305".into(),
            ));
        }
        let (nonce_bytes, encrypted) = ciphertext.split_at(CHACHA_NONCE_LENGTH);
        let cipher = ChaCha20Poly1305::new_from_slice(key)
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))?;
        let nonce = ChaChaNonce::from_slice(nonce_bytes);

        cipher
            .decrypt(nonce, encrypted)
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_key_has_correct_length() {
        assert_eq!(Encryptor::generate_key().len(), KEY_LENGTH);
    }

    #[test]
    fn generated_keys_are_not_identical() {
        assert_ne!(Encryptor::generate_key(), Encryptor::generate_key());
    }

    #[test]
    fn aes_roundtrip() {
        let key = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let ciphertext = encryptor.encrypt(b"hello syntara", &key).unwrap();
        let plaintext = encryptor.decrypt(&ciphertext, &key).unwrap();
        assert_eq!(plaintext, b"hello syntara");
    }

    #[test]
    fn chacha_roundtrip() {
        let key = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::ChaCha20Poly1305);
        let ciphertext = encryptor.encrypt(b"hello syntara", &key).unwrap();
        let plaintext = encryptor.decrypt(&ciphertext, &key).unwrap();
        assert_eq!(plaintext, b"hello syntara");
    }

    #[test]
    fn empty_plaintext_roundtrips() {
        let key = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let ciphertext = encryptor.encrypt(b"", &key).unwrap();
        assert_eq!(encryptor.decrypt(&ciphertext, &key).unwrap(), b"");
    }

    #[test]
    fn rejects_short_key() {
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let err = encryptor.encrypt(b"data", &[0u8; 16]).unwrap_err();
        assert!(matches!(
            err,
            CryptoError::InvalidKeyLength {
                expected: 32,
                got: 16
            }
        ));
    }

    #[test]
    fn rejects_long_key() {
        let encryptor = Encryptor::new(EncryptionAlgorithm::ChaCha20Poly1305);
        let err = encryptor.encrypt(b"data", &[0u8; 64]).unwrap_err();
        assert!(matches!(
            err,
            CryptoError::InvalidKeyLength {
                expected: 32,
                got: 64
            }
        ));
    }

    #[test]
    fn decrypt_fails_with_wrong_key() {
        let key_a = Encryptor::generate_key();
        let key_b = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let ciphertext = encryptor.encrypt(b"secret", &key_a).unwrap();
        assert!(encryptor.decrypt(&ciphertext, &key_b).is_err());
    }

    #[test]
    fn decrypt_fails_on_tampered_ciphertext() {
        let key = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let mut ciphertext = encryptor.encrypt(b"secret", &key).unwrap();
        let last = ciphertext.len() - 1;
        ciphertext[last] ^= 0xFF;
        assert!(encryptor.decrypt(&ciphertext, &key).is_err());
    }

    #[test]
    fn decrypt_rejects_truncated_ciphertext() {
        let key = Encryptor::generate_key();
        let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        assert!(encryptor.decrypt(&[0u8; 4], &key).is_err());
    }

    #[test]
    fn default_algorithm_is_aes() {
        assert_eq!(
            EncryptionAlgorithm::default(),
            EncryptionAlgorithm::Aes256Gcm
        );
        assert_eq!(
            Encryptor::default().algorithm,
            EncryptionAlgorithm::Aes256Gcm
        );
    }

    #[test]
    fn ciphertext_differs_between_algorithms() {
        let key = Encryptor::generate_key();
        let aes = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
        let chacha = Encryptor::new(EncryptionAlgorithm::ChaCha20Poly1305);
        assert!(chacha
            .decrypt(&aes.encrypt(b"data", &key).unwrap(), &key)
            .is_err());
    }
}
