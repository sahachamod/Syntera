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

/// Combines password hashing and JWT issuance/validation for a single auth flow:
/// hash and verify credentials, then mint and validate access/refresh tokens for
/// an [`AuthUser`].
pub struct AuthManager {
    jwt: jwt::JwtManager,
    hasher: PasswordHasher,
}

/// A password hashing algorithm, used by [`AuthManager::hash_password`] and
/// [`AuthManager::verify_password`].
#[derive(Debug, Clone)]
pub enum PasswordHasher {
    Argon2,
    Bcrypt,
    Scrypt,
}

impl AuthManager {
    /// Creates a manager that signs JWTs with `jwt_secret` (HS256) and hashes
    /// passwords with `hasher`.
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

    /// Issues a fresh access token (1 hour) and refresh token (7 days) carrying
    /// `user`'s identity and roles.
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

    /// Verifies an access or refresh token and reconstructs the [`AuthUser`] it
    /// carries. The returned user's `permissions` is always empty — only roles
    /// are embedded in the token; load permissions separately if needed.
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
    use scrypt::password_hash::PasswordHasher as _;
    use scrypt::{
        password_hash::{rand_core::OsRng, SaltString},
        Params, Scrypt,
    };
    let salt = SaltString::generate(&mut OsRng);
    let params = Params::recommended();
    let hash = Scrypt
        .hash_password_customized(password.as_bytes(), None, None, params, &salt)
        .map_err(|e| SyntaraError::Crypto(format!("Scrypt hash failed: {e}")))?;
    Ok(hash.to_string())
}

fn verify_scrypt(password: &str, hash: &str) -> Result<bool, SyntaraError> {
    use scrypt::password_hash::PasswordVerifier;
    use scrypt::{password_hash::PasswordHash, Scrypt};
    let parsed = PasswordHash::new(hash)
        .map_err(|e| SyntaraError::Crypto(format!("Invalid hash format: {e}")))?;
    Ok(Scrypt.verify_password(password.as_bytes(), &parsed).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_with(roles: &[&str], permissions: &[&str]) -> AuthUser {
        AuthUser {
            id: Uuid::new_v4(),
            email: "a@b.com".into(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            permissions: permissions.iter().map(|p| p.to_string()).collect(),
        }
    }

    #[test]
    fn has_role_and_has_permission() {
        let user = user_with(&["admin"], &["posts.write"]);
        assert!(user.has_role("admin"));
        assert!(!user.has_role("guest"));
        assert!(user.has_permission("posts.write"));
        assert!(!user.has_permission("posts.delete"));
    }

    #[test]
    fn has_any_role_matches_on_first_hit() {
        let user = user_with(&["editor"], &[]);
        assert!(user.has_any_role(&["admin", "editor"]));
        assert!(!user.has_any_role(&["admin", "guest"]));
    }

    #[test]
    fn has_all_permissions_requires_every_entry() {
        let user = user_with(&[], &["read", "write"]);
        assert!(user.has_all_permissions(&["read", "write"]));
        assert!(!user.has_all_permissions(&["read", "delete"]));
    }

    #[test]
    fn argon2_hash_and_verify_roundtrip() {
        let auth = AuthManager::new("secret", PasswordHasher::Argon2);
        let hash = auth.hash_password("hunter2").unwrap();
        assert!(auth.verify_password("hunter2", &hash).unwrap());
        assert!(!auth.verify_password("wrong", &hash).unwrap());
    }

    #[test]
    fn bcrypt_hash_and_verify_roundtrip() {
        let auth = AuthManager::new("secret", PasswordHasher::Bcrypt);
        let hash = auth.hash_password("hunter2").unwrap();
        assert!(auth.verify_password("hunter2", &hash).unwrap());
        assert!(!auth.verify_password("wrong", &hash).unwrap());
    }

    #[test]
    fn scrypt_hash_and_verify_roundtrip() {
        let auth = AuthManager::new("secret", PasswordHasher::Scrypt);
        let hash = auth.hash_password("hunter2").unwrap();
        assert!(auth.verify_password("hunter2", &hash).unwrap());
        assert!(!auth.verify_password("wrong", &hash).unwrap());
    }

    #[test]
    fn generate_tokens_then_validate_roundtrips_user_identity() {
        let auth = AuthManager::new("secret", PasswordHasher::Argon2);
        let user = user_with(&["admin"], &[]);
        let pair = auth.generate_tokens(&user).unwrap();
        assert_eq!(pair.token_type, "Bearer");

        let validated = auth.validate_token(&pair.access_token).unwrap();
        assert_eq!(validated.id, user.id);
        assert_eq!(validated.email, user.email);
        assert!(validated.has_role("admin"));
    }

    #[test]
    fn validate_token_rejects_token_from_different_secret() {
        let signer = AuthManager::new("secret-a", PasswordHasher::Argon2);
        let verifier = AuthManager::new("secret-b", PasswordHasher::Argon2);
        let pair = signer.generate_tokens(&user_with(&[], &[])).unwrap();
        assert!(verifier.validate_token(&pair.access_token).is_err());
    }
}
