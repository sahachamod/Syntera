use crate::{CryptoError, Result};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;
use std::fmt;
use zeroize::Zeroize;

pub fn derive_key(master_key: &[u8], context: &str, key_id: &str) -> Result<[u8; 32]> {
    // HKDF-Extract
    let mut extract_mac =
        Hmac::<Sha256>::new_from_slice(context.as_bytes()).map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    extract_mac.update(master_key);
    let prk = extract_mac.finalize().into_bytes();

    // HKDF-Expand
    let info = key_id.as_bytes();
    let mut okm = [0u8; 32];
    let mut t = Vec::new();
    let mut counter = 1u8;

    let mut expand_mac =
        Hmac::<Sha256>::new_from_slice(&prk).map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    expand_mac.update(&t);
    expand_mac.update(info);
    expand_mac.update(&[counter]);
    t = expand_mac.finalize().into_bytes().to_vec();
    okm.copy_from_slice(&t[..32]);

    Ok(okm)
}

pub fn generate_random_bytes(len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

pub fn generate_app_key() -> String {
    let key = generate_random_bytes(32);
    format!("syntara:{}", BASE64.encode(&key))
}

#[derive(Clone)]
pub struct KeyRotation {
    keys: Vec<KeyEntry>,
    current_index: usize,
}

#[derive(Clone)]
struct KeyEntry {
    id: String,
    key: Vec<u8>,
    created_at: chrono::DateTime<chrono::Utc>,
    expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl KeyRotation {
    pub fn new(initial_key: Vec<u8>, key_id: &str) -> Self {
        Self {
            keys: vec![KeyEntry {
                id: key_id.to_string(),
                key: initial_key,
                created_at: chrono::Utc::now(),
                expires_at: None,
            }],
            current_index: 0,
        }
    }

    pub fn rotate(&mut self, new_key: Vec<u8>, key_id: &str, ttl: Option<chrono::Duration>) {
        let expires_at = ttl.map(|d| chrono::Utc::now() + d);
        self.keys.push(KeyEntry {
            id: key_id.to_string(),
            key: new_key,
            created_at: chrono::Utc::now(),
            expires_at,
        });
        self.current_index = self.keys.len() - 1;
    }

    pub fn current_key(&self) -> &[u8] {
        &self.keys[self.current_index].key
    }

    pub fn current_key_id(&self) -> &str {
        &self.keys[self.current_index].id
    }

    pub fn get_key_by_id(&self, id: &str) -> Option<&[u8]> {
        self.keys.iter().find(|e| e.id == id).map(|e| e.key.as_slice())
    }

    pub fn prune_expired(&mut self) {
        let now = chrono::Utc::now();
        let current_id = self.keys[self.current_index].id.clone();
        self.keys.retain(|e| e.expires_at.map_or(true, |exp| exp > now) || e.id == current_id);
        self.current_index = self
            .keys
            .iter()
            .position(|e| e.id == current_id)
            .unwrap_or(0);
    }

    pub fn key_count(&self) -> usize {
        self.keys.len()
    }
}

impl Drop for KeyRotation {
    fn drop(&mut self) {
        for entry in &mut self.keys {
            entry.key.zeroize();
        }
    }
}

#[derive(Clone, Zeroize)]
#[zeroize(drop)]
pub struct SecureString {
    inner: String,
}

impl SecureString {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            inner: value.into(),
        }
    }

    pub fn expose(&self) -> &str {
        &self.inner
    }

    pub fn into_inner(mut self) -> String {
        let val = std::mem::take(&mut self.inner);
        val
    }
}

impl fmt::Debug for SecureString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecureString(***)")
    }
}

impl fmt::Display for SecureString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl From<String> for SecureString {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

impl From<&str> for SecureString {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}
