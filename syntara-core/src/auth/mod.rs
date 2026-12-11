pub mod guard;
pub mod jwt;

use crate::error::SyntaraError;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub roles: HashSet<String>,
    pub permissions: HashSet<String>,
}

impl AuthUser {
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(role)
    }

    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(permission)
    }

    pub fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|r| self.roles.contains(*r))
    }

    pub fn has_all_permissions(&self, permissions: &[&str]) -> bool {
        permissions.iter().all(|p| self.permissions.contains(*p))
    }
}

#[derive(Debug, Clone)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

pub struct AuthManager {
    jwt: jwt::JwtManager,
    hasher: PasswordHasher,
}

#[derive(Debug, Clone)]
pub enum PasswordHasher {
    Argon2,
    Bcrypt,
    Scrypt,
}

impl AuthManager {
    pub fn new(jwt_secret: &str, hasher: PasswordHasher) -> Self {
        Self {
            jwt: jwt::JwtManager::new(jwt_secret),
            hasher,
        }
    }

    pub fn hash_password(&self, password: &str) -> Result<String, SyntaraError> {
        match &self.hasher {
            PasswordHasher::Argon2 => hash_argon2(password),
            PasswordHasher::Bcrypt => hash_bcrypt(password),
            PasswordHasher::Scrypt => hash_scrypt(password),
        }
    }

    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool, SyntaraError> {
        match &self.hasher {
            PasswordHasher::Argon2 => verify_argon2(password, hash),
            PasswordHasher::Bcrypt => verify_bcrypt(password, hash),
            PasswordHasher::Scrypt => verify_scrypt(password, hash),
        }
    }

    pub fn generate_tokens(&self, user: &AuthUser) -> Result<TokenPair, SyntaraError> {
        let claims = jwt::Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            roles: user.roles.iter().cloned().collect(),
            exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
            iat: chrono::Utc::now().timestamp() as usize,
            custom: serde_json::Value::Null,
        };

        let access_token = self.jwt.generate_token(&claims)?;

        let refresh_claims = jwt::Claims {
            exp: (chrono::Utc::now() + chrono::Duration::days(7)).timestamp() as usize,
            ..claims
        };
        let refresh_token = self.jwt.generate_token(&refresh_claims)?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: 3600,
        })
    }

    pub fn validate_token(&self, token: &str) -> Result<AuthUser, SyntaraError> {
        let claims = self.jwt.validate_token(token)?;
        Ok(AuthUser {
            id: claims
                .sub
                .parse()
                .map_err(|_| SyntaraError::Auth("Invalid user ID in token".into()))?,
            email: claims.email,
            roles: claims.roles.into_iter().collect(),
            permissions: HashSet::new(),
        })
    }

    pub fn jwt_manager(&self) -> &jwt::JwtManager {
        &self.jwt
    }
}

fn hash_argon2(password: &str) -> Result<String, SyntaraError> {
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher as _,
    };
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| SyntaraError::Crypto(format!("Argon2 hash failed: {e}")))?;
    Ok(hash.to_string())
}

fn verify_argon2(password: &str, hash: &str) -> Result<bool, SyntaraError> {
    use argon2::{password_hash::PasswordHash, Argon2, PasswordVerifier};
    let parsed = PasswordHash::new(hash)
        .map_err(|e| SyntaraError::Crypto(format!("Invalid hash format: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

fn hash_bcrypt(password: &str) -> Result<String, SyntaraError> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST)
        .map_err(|e| SyntaraError::Crypto(format!("Bcrypt hash failed: {e}")))
}

fn verify_bcrypt(password: &str, hash: &str) -> Result<bool, SyntaraError> {
    bcrypt::verify(password, hash)
        .map_err(|e| SyntaraError::Crypto(format!("Bcrypt verify failed: {e}")))
}

fn hash_scrypt(password: &str) -> Result<String, SyntaraError> {
    use scrypt::{
        password_hash::{rand_core::OsRng, SaltString},
        Params, Scrypt,
    };
    use scrypt::password_hash::PasswordHasher as _;
    let salt = SaltString::generate(&mut OsRng);
    let params = Params::recommended();
    let hash = Scrypt
        .hash_password_customized(password.as_bytes(), None, None, params, &salt)
        .map_err(|e| SyntaraError::Crypto(format!("Scrypt hash failed: {e}")))?;
    Ok(hash.to_string())
}

fn verify_scrypt(password: &str, hash: &str) -> Result<bool, SyntaraError> {
    use scrypt::{password_hash::PasswordHash, Scrypt};
    use scrypt::password_hash::PasswordVerifier;
    let parsed = PasswordHash::new(hash)
        .map_err(|e| SyntaraError::Crypto(format!("Invalid hash format: {e}")))?;
    Ok(Scrypt.verify_password(password.as_bytes(), &parsed).is_ok())
}
