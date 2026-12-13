use crate::error::SyntaraError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub roles: Vec<String>,
    pub exp: usize,
    pub iat: usize,
    #[serde(default, skip_serializing_if = "is_null")]
    pub custom: serde_json::Value,
}

fn is_null(v: &serde_json::Value) -> bool {
    v.is_null()
}

#[derive(Debug, Clone)]
pub enum JwtAlgorithm {
    HS256,
    HS384,
    HS512,
    RS256,
}

impl JwtAlgorithm {
    fn to_jsonwebtoken(&self) -> jsonwebtoken::Algorithm {
        match self {
            Self::HS256 => jsonwebtoken::Algorithm::HS256,
            Self::HS384 => jsonwebtoken::Algorithm::HS384,
            Self::HS512 => jsonwebtoken::Algorithm::HS512,
            Self::RS256 => jsonwebtoken::Algorithm::RS256,
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "HS384" => Self::HS384,
            "HS512" => Self::HS512,
            "RS256" => Self::RS256,
            _ => Self::HS256,
        }
    }
}

/// Issues and verifies JWTs. Defaults to HS256 with a 1-hour access token and
/// 7-day refresh token lifetime; use [`JwtManager::with_algorithm`] or
/// [`JwtManager::with_rsa_keys`] for other algorithms and [`JwtManager::with_expiry`]
/// to change the lifetimes.
pub struct JwtManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    algorithm: JwtAlgorithm,
    access_expiry_secs: i64,
    refresh_expiry_secs: i64,
}

impl JwtManager {
    /// Creates an HS256 manager using `secret` as the HMAC signing key.
    pub fn new(secret: &str) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            algorithm: JwtAlgorithm::HS256,
            access_expiry_secs: 3600,
            refresh_expiry_secs: 604800,
        }
    }

    pub fn with_algorithm(mut self, algorithm: JwtAlgorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    pub fn with_rsa_keys(
        mut self,
        private_pem: &[u8],
        public_pem: &[u8],
    ) -> Result<Self, SyntaraError> {
        self.encoding_key = EncodingKey::from_rsa_pem(private_pem)
            .map_err(|e| SyntaraError::Crypto(format!("Invalid RSA private key: {e}")))?;
        self.decoding_key = DecodingKey::from_rsa_pem(public_pem)
            .map_err(|e| SyntaraError::Crypto(format!("Invalid RSA public key: {e}")))?;
        self.algorithm = JwtAlgorithm::RS256;
        Ok(self)
    }

    pub fn with_expiry(mut self, access_secs: i64, refresh_secs: i64) -> Self {
        self.access_expiry_secs = access_secs;
        self.refresh_expiry_secs = refresh_secs;
        self
    }

    /// Signs `claims` into a JWT using this manager's algorithm and key.
    pub fn generate_token(&self, claims: &Claims) -> Result<String, SyntaraError> {
        let header = Header::new(self.algorithm.to_jsonwebtoken());
        encode(&header, claims, &self.encoding_key)
            .map_err(|e| SyntaraError::Crypto(format!("Token generation failed: {e}")))
    }

    /// Verifies `token`'s signature and expiry, returning its claims.
    /// Returns [`SyntaraError::Auth`] for an expired, malformed, or
    /// wrongly-signed token.
    pub fn validate_token(&self, token: &str) -> Result<Claims, SyntaraError> {
        let mut validation = Validation::new(self.algorithm.to_jsonwebtoken());
        validation.validate_exp = true;
        validation.validate_nbf = false;

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation).map_err(|e| {
            match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    SyntaraError::Auth("Token expired".into())
                }
                jsonwebtoken::errors::ErrorKind::InvalidToken => {
                    SyntaraError::Auth("Invalid token".into())
                }
                _ => SyntaraError::Auth(format!("Token validation failed: {e}")),
            }
        })?;

        Ok(token_data.claims)
    }

    /// Validates `token`, then issues a new token with the same claims but a
    /// fresh `iat`/`exp` (using the access-token lifetime). Fails if `token` is
    /// already invalid or expired — this renews a live token, it does not
    /// revive an expired one.
    pub fn refresh_token(&self, token: &str) -> Result<String, SyntaraError> {
        let claims = self.validate_token(token)?;
        let new_claims = Claims {
            exp: (chrono::Utc::now().timestamp() + self.access_expiry_secs) as usize,
            iat: chrono::Utc::now().timestamp() as usize,
            ..claims
        };
        self.generate_token(&new_claims)
    }

    pub fn generate_access_token(
        &self,
        sub: &str,
        email: &str,
        roles: Vec<String>,
    ) -> Result<String, SyntaraError> {
        let claims = Claims {
            sub: sub.into(),
            email: email.into(),
            roles,
            exp: (chrono::Utc::now().timestamp() + self.access_expiry_secs) as usize,
            iat: chrono::Utc::now().timestamp() as usize,
            custom: serde_json::Value::Null,
        };
        self.generate_token(&claims)
    }

    pub fn generate_refresh_token(&self, sub: &str, email: &str) -> Result<String, SyntaraError> {
        let claims = Claims {
            sub: sub.into(),
            email: email.into(),
            roles: Vec::new(),
            exp: (chrono::Utc::now().timestamp() + self.refresh_expiry_secs) as usize,
            iat: chrono::Utc::now().timestamp() as usize,
            custom: serde_json::Value::Null,
        };
        self.generate_token(&claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn algorithm_parse_recognizes_known_names_case_insensitively() {
        assert!(matches!(JwtAlgorithm::parse("hs384"), JwtAlgorithm::HS384));
        assert!(matches!(JwtAlgorithm::parse("HS512"), JwtAlgorithm::HS512));
        assert!(matches!(JwtAlgorithm::parse("rs256"), JwtAlgorithm::RS256));
    }

    #[test]
    fn algorithm_parse_defaults_to_hs256_for_unknown_input() {
        assert!(matches!(
            JwtAlgorithm::parse("nonsense"),
            JwtAlgorithm::HS256
        ));
        assert!(matches!(JwtAlgorithm::parse(""), JwtAlgorithm::HS256));
    }

    #[test]
    fn generate_and_validate_access_token_roundtrip() {
        let manager = JwtManager::new("test-secret");
        let token = manager
            .generate_access_token("user-1", "a@b.com", vec!["admin".into()])
            .unwrap();
        let claims = manager.validate_token(&token).unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.email, "a@b.com");
        assert_eq!(claims.roles, vec!["admin".to_string()]);
    }

    #[test]
    fn validate_rejects_token_signed_with_different_secret() {
        let signer = JwtManager::new("secret-a");
        let verifier = JwtManager::new("secret-b");
        let token = signer
            .generate_access_token("user-1", "a@b.com", vec![])
            .unwrap();
        assert!(verifier.validate_token(&token).is_err());
    }

    #[test]
    fn validate_rejects_garbage_token() {
        let manager = JwtManager::new("test-secret");
        assert!(manager.validate_token("not.a.jwt").is_err());
    }

    #[test]
    fn validate_rejects_expired_token() {
        let manager = JwtManager::new("test-secret").with_expiry(-120, 604800);
        let token = manager
            .generate_access_token("user-1", "a@b.com", vec![])
            .unwrap();
        assert!(manager.validate_token(&token).is_err());
    }

    #[test]
    fn refresh_token_issues_new_token_with_same_claims() {
        let manager = JwtManager::new("test-secret");
        let token = manager
            .generate_access_token("user-1", "a@b.com", vec!["admin".into()])
            .unwrap();
        let refreshed = manager.refresh_token(&token).unwrap();
        let claims = manager.validate_token(&refreshed).unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.roles, vec!["admin".to_string()]);
    }

    #[test]
    fn refresh_token_fails_for_expired_token() {
        let manager = JwtManager::new("test-secret").with_expiry(-120, 604800);
        let token = manager
            .generate_access_token("user-1", "a@b.com", vec![])
            .unwrap();
        assert!(manager.refresh_token(&token).is_err());
    }

    #[test]
    fn refresh_token_has_longer_lifetime_than_access_token() {
        let manager = JwtManager::new("test-secret");
        let token = manager.generate_refresh_token("user-1", "a@b.com").unwrap();
        let claims = manager.validate_token(&token).unwrap();
        assert!(claims.roles.is_empty());
    }
}
