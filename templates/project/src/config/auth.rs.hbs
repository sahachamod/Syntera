use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiry_secs: u64,
    pub jwt_refresh_expiry_secs: u64,
    pub password_hasher: String,
    pub password_min_length: usize,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: std::env::var("JWT_SECRET")
                .or_else(|_| std::env::var("APP_KEY"))
                .unwrap_or_default(),
            jwt_expiry_secs: 3600,
            jwt_refresh_expiry_secs: 604800,
            password_hasher: "argon2".into(),
            password_min_length: 8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub driver: String,
    pub lifetime_mins: u64,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: String,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            driver: "cookie".into(),
            lifetime_mins: 120,
            secure: true,
            http_only: true,
            same_site: "lax".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfConfig {
    pub enabled: bool,
    pub token_expiry_secs: u64,
}

impl Default for CsrfConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            token_expiry_secs: 3600,
        }
    }
}
