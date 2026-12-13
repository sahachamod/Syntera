use crate::{CryptoError, Result};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;
use std::fmt;
use zeroize::Zeroize;

/// Derives a 32-byte subkey from `master_key` using HKDF (HMAC-SHA256), scoped by
/// `context` and `key_id`. Deterministic: the same inputs always yield the same
/// key, and different `context`/`key_id` values yield independent keys.
pub fn derive_key(master_key: &[u8], context: &str, key_id: &str) -> Result<[u8; 32]> {
    // HKDF-Extract
    let mut extract_mac = Hmac::<Sha256>::new_from_slice(context.as_bytes())
        .map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    extract_mac.update(master_key);
    let prk = extract_mac.finalize().into_bytes();

    // HKDF-Expand
    let info = key_id.as_bytes();
    let mut okm = [0u8; 32];
    let mut t = Vec::new();
    let counter = 1u8;

    let mut expand_mac = Hmac::<Sha256>::new_from_slice(&prk)
        .map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    expand_mac.update(&t);
    expand_mac.update(info);
    expand_mac.update(&[counter]);
    t = expand_mac.finalize().into_bytes().to_vec();
    okm.copy_from_slice(&t[..32]);

    Ok(okm)
}

/// Fills a `Vec<u8>` of the given length with cryptographically random bytes.
pub fn generate_random_bytes(len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

/// Generates a random 32-byte application key, base64-encoded with a `syntara:` prefix.
pub fn generate_app_key() -> String {
    let key = generate_random_bytes(32);
    format!("syntara:{}", BASE64.encode(&key))
}

/// Holds a history of keys identified by ID, with one marked "current" and
/// optionally timed out, so a secret (e.g. an encryption key) can be rotated
/// without immediately invalidating data encrypted under the previous key.
#[derive(Clone)]
pub struct KeyRotation {
    keys: Vec<KeyEntry>,
    current_index: usize,
}

#[derive(Clone)]
struct KeyEntry {
    id: String,
    key: Vec<u8>,
    _created_at: chrono::DateTime<chrono::Utc>,
    expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl KeyRotation {
    /// Starts a key history with a single, non-expiring key as the current one.
    pub fn new(initial_key: Vec<u8>, key_id: &str) -> Self {
        Self {
            keys: vec![KeyEntry {
                id: key_id.to_string(),
                key: initial_key,
                _created_at: chrono::Utc::now(),
                expires_at: None,
            }],
            current_index: 0,
        }
    }

    /// Adds `new_key` as the current key, keeping the previous key(s) around
    /// (reachable via [`KeyRotation::get_key_by_id`]) so data encrypted under
    /// them can still be decrypted. `ttl`, if given, marks when the new key
    /// itself should be considered expired by [`KeyRotation::prune_expired`].
    pub fn rotate(&mut self, new_key: Vec<u8>, key_id: &str, ttl: Option<chrono::Duration>) {
        let expires_at = ttl.map(|d| chrono::Utc::now() + d);
        self.keys.push(KeyEntry {
            id: key_id.to_string(),
            key: new_key,
            _created_at: chrono::Utc::now(),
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
        self.keys
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.key.as_slice())
    }

    /// Drops every key that has expired, except the current key (which is never
    /// pruned even past its own expiry, since it would leave the rotation with
    /// no current key at all).
    pub fn prune_expired(&mut self) {
        let now = chrono::Utc::now();
        let current_id = self.keys[self.current_index].id.clone();
        self.keys
            .retain(|e| e.expires_at.is_none_or(|exp| exp > now) || e.id == current_id);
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

/// A `String` wrapper that zeroes its memory on drop and never reveals its
/// contents through [`Debug`](fmt::Debug) or [`Display`](fmt::Display)
/// (both print `***`). Use [`SecureString::expose`] when the real value is needed.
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
        std::mem::take(&mut self.inner)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_key_is_deterministic() {
        let master = b"master-secret";
        let a = derive_key(master, "ctx", "key-1").unwrap();
        let b = derive_key(master, "ctx", "key-1").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn derive_key_differs_by_context_or_id() {
        let master = b"master-secret";
        let base = derive_key(master, "ctx", "key-1").unwrap();
        assert_ne!(base, derive_key(master, "other-ctx", "key-1").unwrap());
        assert_ne!(base, derive_key(master, "ctx", "key-2").unwrap());
    }

    #[test]
    fn generate_random_bytes_has_requested_length() {
        assert_eq!(generate_random_bytes(16).len(), 16);
        assert_eq!(generate_random_bytes(0).len(), 0);
    }

    #[test]
    fn generate_random_bytes_is_not_constant() {
        assert_ne!(generate_random_bytes(32), generate_random_bytes(32));
    }

    #[test]
    fn generate_app_key_has_expected_prefix() {
        let key = generate_app_key();
        assert!(key.starts_with("syntara:"));
    }

    #[test]
    fn key_rotation_starts_with_initial_key() {
        let rotation = KeyRotation::new(vec![1, 2, 3], "v1");
        assert_eq!(rotation.current_key(), &[1, 2, 3]);
        assert_eq!(rotation.current_key_id(), "v1");
        assert_eq!(rotation.key_count(), 1);
    }

    #[test]
    fn key_rotation_rotate_switches_current_key() {
        let mut rotation = KeyRotation::new(vec![1], "v1");
        rotation.rotate(vec![2], "v2", None);
        assert_eq!(rotation.current_key(), &[2]);
        assert_eq!(rotation.current_key_id(), "v2");
        assert_eq!(rotation.key_count(), 2);
        assert_eq!(rotation.get_key_by_id("v1"), Some(&[1][..]));
        assert_eq!(rotation.get_key_by_id("v2"), Some(&[2][..]));
        assert_eq!(rotation.get_key_by_id("missing"), None);
    }

    #[test]
    fn prune_expired_removes_only_expired_non_current_keys() {
        let mut rotation = KeyRotation::new(vec![1], "v1");
        rotation.rotate(vec![2], "v2", Some(chrono::Duration::seconds(-10)));
        rotation.rotate(vec![3], "v3", None);
        // v2 is expired and not current; v1 has no expiry; v3 is current.
        rotation.prune_expired();
        assert_eq!(rotation.key_count(), 2);
        assert_eq!(rotation.get_key_by_id("v2"), None);
        assert_eq!(rotation.current_key_id(), "v3");
    }

    #[test]
    fn prune_expired_keeps_expired_key_if_it_is_current() {
        let mut rotation = KeyRotation::new(vec![1], "v1");
        rotation.rotate(vec![2], "v2", Some(chrono::Duration::seconds(-10)));
        // v2 is both expired and current, so it must survive the prune; v1 has no
        // expiry at all, so it survives too.
        rotation.prune_expired();
        assert_eq!(rotation.key_count(), 2);
        assert_eq!(rotation.current_key_id(), "v2");
        assert_eq!(rotation.get_key_by_id("v1"), Some(&[1][..]));
    }

    #[test]
    fn secure_string_exposes_value_but_hides_it_in_debug() {
        let secret = SecureString::from("top-secret");
        assert_eq!(secret.expose(), "top-secret");
        assert_eq!(format!("{secret:?}"), "SecureString(***)");
        assert_eq!(format!("{secret}"), "***");
    }

    #[test]
    fn secure_string_into_inner_returns_value() {
        let secret = SecureString::new("top-secret".to_string());
        assert_eq!(secret.into_inner(), "top-secret");
    }
}
