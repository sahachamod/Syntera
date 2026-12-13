//! Symmetric encryption and password hashing basics.
//!
//! Run with: `cargo run -p syntara-crypto --example encrypt_and_hash`

use syntara_crypto::{EncryptionAlgorithm, Encryptor, HashAlgorithm, PasswordHasher};

fn main() -> syntara_crypto::Result<()> {
    // Symmetric encryption: generate a key, round-trip a message through it.
    let encryptor = Encryptor::new(EncryptionAlgorithm::Aes256Gcm);
    let key = Encryptor::generate_key();

    let plaintext = b"the launch codes are 00000000";
    let ciphertext = encryptor.encrypt(plaintext, &key)?;
    let decrypted = encryptor.decrypt(&ciphertext, &key)?;
    assert_eq!(decrypted, plaintext);
    println!(
        "encrypted {} bytes -> {} bytes, round-trip OK",
        plaintext.len(),
        ciphertext.len()
    );

    // Password hashing: hash a password, then verify it (and a wrong one).
    let hasher = PasswordHasher::new(HashAlgorithm::Argon2id);
    let hash = hasher.hash_password("correct horse battery staple")?;
    println!("hash: {hash}");

    assert!(hasher.verify_password("correct horse battery staple", &hash)?);
    assert!(!hasher.verify_password("wrong password", &hash)?);
    println!("password verification OK");

    Ok(())
}
