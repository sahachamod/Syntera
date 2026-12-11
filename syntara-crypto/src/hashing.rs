use crate::{CryptoError, Result};

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher as Argon2Hasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HashAlgorithm {
    Argon2id,
    Bcrypt,
    Scrypt,
}

impl Default for HashAlgorithm {
    fn default() -> Self {
        Self::Argon2id
    }
}

#[derive(Debug, Clone)]
pub struct PasswordHasher {
    algorithm: HashAlgorithm,
    argon2_m_cost: u32,
    argon2_t_cost: u32,
    argon2_p_cost: u32,
    bcrypt_cost: u32,
    scrypt_log_n: u8,
}

impl Default for PasswordHasher {
    fn default() -> Self {
        Self {
            algorithm: HashAlgorithm::default(),
            argon2_m_cost: 19456,
            argon2_t_cost: 2,
            argon2_p_cost: 1,
            bcrypt_cost: 12,
            scrypt_log_n: 15,
        }
    }
}

impl PasswordHasher {
    pub fn new(algorithm: HashAlgorithm) -> Self {
        Self {
            algorithm,
            ..Default::default()
        }
    }

    pub fn with_argon2_params(mut self, m_cost: u32, t_cost: u32, p_cost: u32) -> Self {
        self.argon2_m_cost = m_cost;
        self.argon2_t_cost = t_cost;
        self.argon2_p_cost = p_cost;
        self
    }

    pub fn with_bcrypt_cost(mut self, cost: u32) -> Self {
        self.bcrypt_cost = cost;
        self
    }

    pub fn with_scrypt_log_n(mut self, log_n: u8) -> Self {
        self.scrypt_log_n = log_n;
        self
    }

    pub fn hash_password(&self, password: &str) -> Result<String> {
        match self.algorithm {
            HashAlgorithm::Argon2id => self.hash_argon2(password),
            HashAlgorithm::Bcrypt => self.hash_bcrypt(password),
            HashAlgorithm::Scrypt => self.hash_scrypt(password),
        }
    }

    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let algo = Self::detect_algorithm(hash)?;
        match algo {
            HashAlgorithm::Argon2id => Self::verify_argon2(password, hash),
            HashAlgorithm::Bcrypt => Self::verify_bcrypt(password, hash),
            HashAlgorithm::Scrypt => Self::verify_scrypt(password, hash),
        }
    }

    fn detect_algorithm(hash: &str) -> Result<HashAlgorithm> {
        if hash.starts_with("$argon2") {
            Ok(HashAlgorithm::Argon2id)
        } else if hash.starts_with("$2b$") || hash.starts_with("$2a$") || hash.starts_with("$2y$") {
            Ok(HashAlgorithm::Bcrypt)
        } else if hash.starts_with("$scrypt$") || hash.starts_with("$7$") {
            Ok(HashAlgorithm::Scrypt)
        } else {
            Err(CryptoError::UnsupportedAlgorithm(
                "cannot detect hash algorithm from format".into(),
            ))
        }
    }

    fn hash_argon2(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let params = Params::new(self.argon2_m_cost, self.argon2_t_cost, self.argon2_p_cost, None)
            .map_err(|e| CryptoError::HashingError(e.to_string()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| CryptoError::HashingError(e.to_string()))?;
        Ok(hash.to_string())
    }

    fn verify_argon2(password: &str, hash: &str) -> Result<bool> {
        let parsed = PasswordHash::new(hash).map_err(|e| CryptoError::VerificationError(e.to_string()))?;
        let argon2 = Argon2::default();
        Ok(argon2.verify_password(password.as_bytes(), &parsed).is_ok())
    }

    fn hash_bcrypt(&self, password: &str) -> Result<String> {
        bcrypt::hash(password, self.bcrypt_cost).map_err(|e| CryptoError::HashingError(e.to_string()))
    }

    fn verify_bcrypt(password: &str, hash: &str) -> Result<bool> {
        bcrypt::verify(password, hash).map_err(|e| CryptoError::VerificationError(e.to_string()))
    }

    fn hash_scrypt(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let params = scrypt::Params::new(self.scrypt_log_n, 8, 1, 32)
            .map_err(|e| CryptoError::HashingError(e.to_string()))?;
        let hasher = scrypt::Scrypt;
        let hash = <scrypt::Scrypt as Argon2Hasher>::hash_password_customized(
            &hasher,
            password.as_bytes(),
            None,
            None,
            params.into(),
            &salt,
        )
        .map_err(|e| CryptoError::HashingError(e.to_string()))?;
        Ok(hash.to_string())
    }

    fn verify_scrypt(password: &str, hash: &str) -> Result<bool> {
        let parsed = PasswordHash::new(hash).map_err(|e| CryptoError::VerificationError(e.to_string()))?;
        Ok(scrypt::Scrypt.verify_password(password.as_bytes(), &parsed).is_ok())
    }
}
