use crate::error::SyntaraError;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// Layered application configuration, merged in order of increasing priority:
/// `syntara.toml`, `config/default.*`, `config/{SYNTARA_ENV}.*`, then
/// `SYNTARA__`-prefixed environment variables (double underscore as the nesting
/// separator, e.g. `SYNTARA__DATABASE__PORT`). `.env` is loaded first so its
/// values are visible to the environment layer.
#[derive(Debug, Clone)]
pub struct Config {
    inner: Arc<RwLock<config::Config>>,
}

impl Config {
    /// Loads configuration rooted at `base_path` (where `.env` and
    /// `syntara.toml` are looked for). All config files are optional; missing
    /// ones are silently skipped.
    pub fn load(base_path: &Path) -> Result<Self, SyntaraError> {
        let _ = dotenvy::from_path(base_path.join(".env"));

        let settings = config::Config::builder()
            .add_source(config::File::from(base_path.join("syntara.toml")).required(false))
            .add_source(config::File::from(base_path.join("config/default")).required(false))
            .add_source(
                config::File::from(base_path.join(format!(
                    "config/{}",
                    std::env::var("SYNTARA_ENV").unwrap_or_else(|_| "development".into())
                )))
                .required(false),
            )
            .add_source(config::Environment::with_prefix("SYNTARA").separator("__"))
            .build()
            .map_err(|e| SyntaraError::Config(e.to_string()))?;

        Ok(Self {
            inner: Arc::new(RwLock::new(settings)),
        })
    }

    pub fn get<'de, T: Deserialize<'de>>(&self, key: &str) -> Result<T, SyntaraError> {
        self.inner
            .read()
            .get::<T>(key)
            .map_err(|e| SyntaraError::Config(format!("{key}: {e}")))
    }

    pub fn get_or<'de, T: Deserialize<'de>>(&self, key: &str, default: T) -> T {
        self.get(key).unwrap_or(default)
    }

    pub fn set(&self, key: &str, value: impl Into<config::Value>) -> Result<(), SyntaraError> {
        let current = self.inner.read().clone();
        let updated = config::Config::builder()
            .add_source(current)
            .set_override(key, value.into())
            .map_err(|e| SyntaraError::Config(e.to_string()))?
            .build()
            .map_err(|e| SyntaraError::Config(e.to_string()))?;
        *self.inner.write() = updated;
        Ok(())
    }

    pub fn server(&self) -> ServerConfig {
        self.get("server").unwrap_or_default()
    }

    pub fn database(&self) -> DatabaseConfig {
        self.get("database").unwrap_or_default()
    }

    pub fn auth(&self) -> AuthConfig {
        self.get("auth").unwrap_or_default()
    }

    pub fn mail(&self) -> MailConfig {
        self.get("mail").unwrap_or_default()
    }

    pub fn crypto(&self) -> CryptoConfig {
        self.get("crypto").unwrap_or_default()
    }

    pub fn cors(&self) -> CorsConfig {
        self.get("cors").unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: Option<usize>,
    pub tls_cert: Option<String>,
    pub tls_key: Option<String>,
    pub request_timeout_secs: u64,
    pub body_limit_bytes: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 3000,
            workers: None,
            tls_cert: None,
            tls_key: None,
            request_timeout_secs: 30,
            body_limit_bytes: 10 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseConfig {
    pub driver: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    /// The file path for embedded drivers (sqlite, ...), where `database` is
    /// just a logical name rather than where the data actually lives. Falls
    /// back to `database` when unset.
    pub path: Option<String>,
    pub username: String,
    pub password: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub ssl_mode: String,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            driver: "postgres".into(),
            host: "127.0.0.1".into(),
            port: 5432,
            database: "syntara_app".into(),
            path: None,
            username: "syntara".into(),
            password: String::new(),
            max_connections: 10,
            min_connections: 1,
            connect_timeout_secs: 5,
            idle_timeout_secs: 300,
            ssl_mode: "prefer".into(),
        }
    }
}

impl DatabaseConfig {
    /// Builds a connection URL for the database backends `syntara-orm`
    /// actually implements (`postgres`, `mysql`/`mariadb`, `sqlite`,
    /// `mongodb`, `redis`). Returns `None` for any other `driver` value, since
    /// no real driver exists for it yet.
    pub fn connection_url(&self) -> Option<String> {
        let scheme = match self.driver.as_str() {
            "postgres" | "postgresql" => "postgres",
            "mysql" | "mariadb" => "mysql",
            "sqlite" => {
                let path = self.path.as_deref().unwrap_or(&self.database);
                return Some(format!("sqlite://{path}"));
            }
            // Redis URLs use a numeric db index as the path (e.g. `/0`), not a
            // database name, so `self.database` doesn't belong here.
            "redis" => {
                let mut url =
                    url::Url::parse(&format!("redis://{}:{}", self.host, self.port)).ok()?;
                if !self.username.is_empty() {
                    url.set_username(&self.username).ok()?;
                }
                if !self.password.is_empty() {
                    url.set_password(Some(&self.password)).ok()?;
                }
                return Some(url.to_string());
            }
            "mongodb" => "mongodb",
            _ => return None,
        };

        let mut url = url::Url::parse(&format!(
            "{scheme}://{}:{}/{}",
            self.host, self.port, self.database
        ))
        .ok()?;
        if !self.username.is_empty() {
            url.set_username(&self.username).ok()?;
        }
        if !self.password.is_empty() {
            url.set_password(Some(&self.password)).ok()?;
        }
        Some(url.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_algorithm: String,
    pub access_token_expiry_secs: i64,
    pub refresh_token_expiry_secs: i64,
    pub password_hasher: String,
    pub password_min_length: usize,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: String::new(),
            jwt_algorithm: "HS256".into(),
            access_token_expiry_secs: 3600,
            refresh_token_expiry_secs: 604800,
            password_hasher: "argon2".into(),
            password_min_length: 8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MailConfig {
    pub driver: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub encryption: String,
    pub from_address: String,
    pub from_name: String,
}

impl Default for MailConfig {
    fn default() -> Self {
        Self {
            driver: "smtp".into(),
            host: "localhost".into(),
            port: 587,
            username: String::new(),
            password: String::new(),
            encryption: "tls".into(),
            from_address: "noreply@localhost".into(),
            from_name: "Syntara App".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CryptoConfig {
    pub default_hasher: String,
    pub default_cipher: String,
    pub use_post_quantum: bool,
    pub app_key: String,
}

impl Default for CryptoConfig {
    fn default() -> Self {
        Self {
            default_hasher: "argon2".into(),
            default_cipher: "aes-256-gcm".into(),
            use_post_quantum: true,
            app_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CorsConfig {
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age_secs: u64,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            allowed_origins: vec!["*".into()],
            allowed_methods: vec![
                "GET".into(),
                "POST".into(),
                "PUT".into(),
                "PATCH".into(),
                "DELETE".into(),
                "OPTIONS".into(),
            ],
            allowed_headers: vec!["*".into()],
            allow_credentials: false,
            max_age_secs: 86400,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(driver: &str) -> DatabaseConfig {
        DatabaseConfig {
            driver: driver.into(),
            host: "db.internal".into(),
            port: 5432,
            database: "app_db".into(),
            username: "app".into(),
            password: String::new(),
            ..Default::default()
        }
    }

    #[test]
    fn connection_url_builds_postgres_url() {
        let url = db("postgres").connection_url().unwrap();
        assert_eq!(url, "postgres://app@db.internal:5432/app_db");
    }

    #[test]
    fn connection_url_builds_mysql_url_for_mysql_and_mariadb() {
        assert_eq!(
            db("mysql").connection_url().unwrap(),
            "mysql://app@db.internal:5432/app_db"
        );
        assert_eq!(
            db("mariadb").connection_url().unwrap(),
            "mysql://app@db.internal:5432/app_db"
        );
    }

    #[test]
    fn connection_url_percent_encodes_credentials() {
        let mut config = db("postgres");
        config.username = "a user".into();
        config.password = "p@ss:word".into();
        let url = config.connection_url().unwrap();
        assert_eq!(
            url,
            "postgres://a%20user:p%40ss%3Aword@db.internal:5432/app_db"
        );
    }

    #[test]
    fn connection_url_omits_credentials_when_empty() {
        let mut config = db("postgres");
        config.username = String::new();
        let url = config.connection_url().unwrap();
        assert_eq!(url, "postgres://db.internal:5432/app_db");
    }

    #[test]
    fn connection_url_for_sqlite_uses_database_as_path_only() {
        let mut config = db("sqlite");
        config.database = "app.db".into();
        assert_eq!(config.connection_url().unwrap(), "sqlite://app.db");
    }

    #[test]
    fn connection_url_for_sqlite_prefers_path_over_database() {
        let mut config = db("sqlite");
        config.database = "app".into();
        config.path = Some("database/app.db".into());
        assert_eq!(config.connection_url().unwrap(), "sqlite://database/app.db");
    }

    #[test]
    fn connection_url_for_redis_has_no_database_path() {
        let url = db("redis").connection_url().unwrap();
        assert_eq!(url, "redis://app@db.internal:5432");
    }

    #[test]
    fn connection_url_for_mongodb_includes_database_path() {
        let url = db("mongodb").connection_url().unwrap();
        assert_eq!(url, "mongodb://app@db.internal:5432/app_db");
    }

    #[test]
    fn connection_url_is_none_for_unimplemented_drivers() {
        assert!(db("oracle").connection_url().is_none());
        assert!(db("mssql").connection_url().is_none());
        assert!(db("cassandra").connection_url().is_none());
    }
}
