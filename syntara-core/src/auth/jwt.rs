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
    #[serde(skip_serializing_if = "is_null")]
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

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "HS384" => Self::HS384,
            "HS512" => Self::HS512,
            "RS256" => Self::RS256,
            _ => Self::HS256,
        }
    }
}

pub struct JwtManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    algorithm: JwtAlgorithm,
    access_expiry_secs: i64,
    refresh_expiry_secs: i64,
}

impl JwtManager {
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

    pub fn with_rsa_keys(mut self, private_pem: &[u8], public_pem: &[u8]) -> Result<Self, SyntaraError> {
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

    pub fn generate_token(&self, claims: &Claims) -> Result<String, SyntaraError> {
        let header = Header::new(self.algorithm.to_jsonwebtoken());
        encode(&header, claims, &self.encoding_key)
            .map_err(|e| SyntaraError::Crypto(format!("Token generation failed: {e}")))
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims, SyntaraError> {
        let mut validation = Validation::new(self.algorithm.to_jsonwebtoken());
        validation.validate_exp = true;
        validation.validate_nbf = false;

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    SyntaraError::Auth("Token expired".into())
                }
                jsonwebtoken::errors::ErrorKind::InvalidToken => {
                    SyntaraError::Auth("Invalid token".into())
                }
                _ => SyntaraError::Auth(format!("Token validation failed: {e}")),
            })?;

        Ok(token_data.claims)
    }

    pub fn refresh_token(&self, token: &str) -> Result<String, SyntaraError> {
        let claims = self.validate_token(token)?;
        let new_claims = Claims {
            exp: (chrono::Utc::now().timestamp() + self.access_expiry_secs) as usize,
            iat: chrono::Utc::now().timestamp() as usize,
            ..claims
        };
        self.generate_token(&new_claims)
    }

    pub fn generate_access_token(&self, sub: &str, email: &str, roles: Vec<String>) -> Result<String, SyntaraError> {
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
