//! Cryptography primitives for Syntara: symmetric encryption ([`Encryptor`]),
//! password hashing ([`PasswordHasher`]), key derivation/rotation
//! ([`key_management`]), post-quantum KEM/signatures ([`pqc`]), and HMAC signing
//! ([`signing`]).
//!
//! Every fallible operation returns [`Result<T>`] = `Result<T, CryptoError>`.

pub mod encryption;
pub mod hashing;
pub mod key_management;
pub mod pqc;
pub mod signing;

pub use encryption::{EncryptionAlgorithm, Encryptor};
pub use hashing::{HashAlgorithm, PasswordHasher};
pub use key_management::{
    derive_key, generate_app_key, generate_random_bytes, KeyRotation, SecureString,
};
pub use pqc::{PqcKem, PqcSigner};
pub use signing::{HmacSha256, Signer};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("hashing failed: {0}")]
    HashingError(String),

    #[error("verification failed: {0}")]
    VerificationError(String),

    #[error("encryption failed: {0}")]
    EncryptionError(String),

    #[error("decryption failed: {0}")]
    DecryptionError(String),

    #[error("invalid key length: expected {expected}, got {got}")]
    InvalidKeyLength { expected: usize, got: usize },

    #[error("invalid ciphertext: {0}")]
    InvalidCiphertext(String),

    #[error("signing failed: {0}")]
    SigningError(String),

    #[error("signature verification failed")]
    InvalidSignature,

    #[error("key generation failed: {0}")]
    KeyGenerationError(String),

    #[error("key derivation failed: {0}")]
    KeyDerivationError(String),

    #[error("post-quantum operation failed: {0}")]
    PqcError(String),

    #[error("unsupported algorithm: {0}")]
    UnsupportedAlgorithm(String),
}

pub type Result<T> = std::result::Result<T, CryptoError>;
