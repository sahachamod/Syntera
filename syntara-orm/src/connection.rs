use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{DatabaseType, OrmError, OrmResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolConfig {
    pub min_connections: u32,
    pub max_connections: u32,
    pub connect_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub max_lifetime_secs: u64,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            min_connections: 2,
            max_connections: 10,
            connect_timeout_secs: 30,
            idle_timeout_secs: 600,
            max_lifetime_secs: 1800,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub db_type: DatabaseType,
    pub database_name: Option<String>,
    pub pool: PoolConfig,
}

impl DatabaseConfig {
    pub fn new(url: &str) -> OrmResult<Self> {
        let db_type = DatabaseType::from_url(url)?;
        Ok(Self {
            url: url.to_string(),
            db_type,
            database_name: None,
            pool: PoolConfig::default(),
        })
    }

    pub fn with_pool(mut self, pool: PoolConfig) -> Self {
        self.pool = pool;
        self
    }

    pub fn with_database_name(mut self, name: &str) -> Self {
        self.database_name = Some(name.to_string());
        self
    }

    pub fn from_env() -> OrmResult<Self> {
        let url = std::env::var("DATABASE_URL").map_err(|_| {
            OrmError::ConfigError("DATABASE_URL environment variable not set".into())
        })?;
        Self::new(&url)
    }

    pub fn from_env_or(key: &str) -> OrmResult<Self> {
        let url = std::env::var(key)
            .map_err(|_| OrmError::ConfigError(format!("{key} environment variable not set")))?;
        Self::new(&url)
    }
}

#[derive(Clone)]
pub enum ConnectionPool {
    Postgres(sqlx::PgPool),
    MySQL(sqlx::MySqlPool),
    SQLite(sqlx::SqlitePool),
    Mongo(mongodb::Client),
    Redis(Box<redis::aio::ConnectionManager>),
}

impl ConnectionPool {
    pub fn db_type(&self) -> DatabaseType {
        match self {
            Self::Postgres(_) => DatabaseType::Postgres,
            Self::MySQL(_) => DatabaseType::MySQL,
            Self::SQLite(_) => DatabaseType::SQLite,
            Self::Mongo(_) => DatabaseType::MongoDB,
            Self::Redis(_) => DatabaseType::Redis,
        }
    }

    pub fn as_postgres(&self) -> OrmResult<&sqlx::PgPool> {
        match self {
            Self::Postgres(pool) => Ok(pool),
            other => Err(OrmError::DriverError(format!(
                "Expected PostgreSQL pool, got {}",
                other.db_type()
            ))),
        }
    }

    pub fn as_mysql(&self) -> OrmResult<&sqlx::MySqlPool> {
        match self {
            Self::MySQL(pool) => Ok(pool),
            other => Err(OrmError::DriverError(format!(
                "Expected MySQL pool, got {}",
                other.db_type()
            ))),
        }
    }

    pub fn as_sqlite(&self) -> OrmResult<&sqlx::SqlitePool> {
        match self {
            Self::SQLite(pool) => Ok(pool),
            other => Err(OrmError::DriverError(format!(
                "Expected SQLite pool, got {}",
                other.db_type()
            ))),
        }
    }

    pub fn as_mongo(&self) -> OrmResult<&mongodb::Client> {
        match self {
            Self::Mongo(client) => Ok(client),
            other => Err(OrmError::DriverError(format!(
                "Expected MongoDB client, got {}",
                other.db_type()
            ))),
        }
    }

    pub fn as_redis(&self) -> OrmResult<&redis::aio::ConnectionManager> {
        match self {
            Self::Redis(mgr) => Ok(mgr),
            other => Err(OrmError::DriverError(format!(
                "Expected Redis connection, got {}",
                other.db_type()
            ))),
        }
    }
}

impl std::fmt::Debug for ConnectionPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ConnectionPool({})", self.db_type())
    }
}

pub async fn connect(config: &DatabaseConfig) -> OrmResult<ConnectionPool> {
    match config.db_type {
        DatabaseType::Postgres => {
            let pool = sqlx::postgres::PgPoolOptions::new()
                .min_connections(config.pool.min_connections)
                .max_connections(config.pool.max_connections)
                .acquire_timeout(Duration::from_secs(config.pool.connect_timeout_secs))
                .idle_timeout(Duration::from_secs(config.pool.idle_timeout_secs))
                .max_lifetime(Duration::from_secs(config.pool.max_lifetime_secs))
                .connect(&config.url)
                .await
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            Ok(ConnectionPool::Postgres(pool))
        }
        DatabaseType::MySQL => {
            let pool = sqlx::mysql::MySqlPoolOptions::new()
                .min_connections(config.pool.min_connections)
                .max_connections(config.pool.max_connections)
                .acquire_timeout(Duration::from_secs(config.pool.connect_timeout_secs))
                .idle_timeout(Duration::from_secs(config.pool.idle_timeout_secs))
                .max_lifetime(Duration::from_secs(config.pool.max_lifetime_secs))
                .connect(&config.url)
                .await
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            Ok(ConnectionPool::MySQL(pool))
        }
        DatabaseType::SQLite => {
            // sqlx won't create a missing database *file* unless told to, and
            // won't create missing parent *directories* even then — a fresh
            // project's configured sqlite path otherwise fails to connect at all.
            let options: sqlx::sqlite::SqliteConnectOptions = config
                .url
                .parse()
                .map_err(|e: sqlx::Error| OrmError::ConnectionFailed(e.to_string()))?;
            if let Some(path) = options.get_filename().parent() {
                if !path.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(path);
                }
            }
            let options = options.create_if_missing(true);

            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .min_connections(config.pool.min_connections)
                .max_connections(config.pool.max_connections)
                .acquire_timeout(Duration::from_secs(config.pool.connect_timeout_secs))
                .idle_timeout(Duration::from_secs(config.pool.idle_timeout_secs))
                .max_lifetime(Duration::from_secs(config.pool.max_lifetime_secs))
                .connect_with(options)
                .await
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            Ok(ConnectionPool::SQLite(pool))
        }
        DatabaseType::MongoDB => {
            let mut client_options = mongodb::options::ClientOptions::parse(&config.url)
                .await
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            client_options.min_pool_size = Some(config.pool.min_connections);
            client_options.max_pool_size = Some(config.pool.max_connections);
            client_options.connect_timeout =
                Some(Duration::from_secs(config.pool.connect_timeout_secs));
            client_options.max_idle_time = Some(Duration::from_secs(config.pool.idle_timeout_secs));
            let client = mongodb::Client::with_options(client_options)
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            Ok(ConnectionPool::Mongo(client))
        }
        DatabaseType::Redis => {
            let client = redis::Client::open(config.url.as_str())
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            let mgr = redis::aio::ConnectionManager::new(client)
                .await
                .map_err(|e| OrmError::ConnectionFailed(e.to_string()))?;
            Ok(ConnectionPool::Redis(Box::new(mgr)))
        }
    }
}

#[async_trait::async_trait]
pub trait HealthCheck {
    async fn is_healthy(&self) -> bool;
}

#[async_trait::async_trait]
impl HealthCheck for ConnectionPool {
    async fn is_healthy(&self) -> bool {
        match self {
            ConnectionPool::Postgres(pool) => sqlx::query("SELECT 1").execute(pool).await.is_ok(),
            ConnectionPool::MySQL(pool) => sqlx::query("SELECT 1").execute(pool).await.is_ok(),
            ConnectionPool::SQLite(pool) => sqlx::query("SELECT 1").execute(pool).await.is_ok(),
            ConnectionPool::Mongo(client) => client
                .database("admin")
                .run_command(mongodb::bson::doc! { "ping": 1 })
                .await
                .is_ok(),
            ConnectionPool::Redis(mgr) => {
                let mut conn = mgr.as_ref().clone();
                redis::cmd("PING")
                    .query_async::<String>(&mut conn)
                    .await
                    .is_ok()
            }
        }
    }
}

pub struct ConnectionManager {
    pools: Arc<RwLock<HashMap<String, ConnectionPool>>>,
    configs: Arc<RwLock<HashMap<String, DatabaseConfig>>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            pools: Arc::new(RwLock::new(HashMap::new())),
            configs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn register(&self, name: &str, config: DatabaseConfig) {
        self.configs.write().await.insert(name.to_string(), config);
    }

    pub async fn connect(&self, name: &str) -> OrmResult<ConnectionPool> {
        {
            let pools = self.pools.read().await;
            if let Some(pool) = pools.get(name) {
                return Ok(pool.clone());
            }
        }

        let config = {
            let configs = self.configs.read().await;
            configs.get(name).cloned().ok_or_else(|| {
                OrmError::ConfigError(format!("No config registered for '{name}'"))
            })?
        };

        let pool = connect(&config).await?;
        self.pools
            .write()
            .await
            .insert(name.to_string(), pool.clone());
        Ok(pool)
    }

    pub async fn get(&self, name: &str) -> OrmResult<ConnectionPool> {
        self.pools
            .read()
            .await
            .get(name)
            .cloned()
            .ok_or_else(|| OrmError::ConfigError(format!("Pool '{name}' not connected")))
    }

    pub async fn default_pool(&self) -> OrmResult<ConnectionPool> {
        self.get("default").await
    }

    pub async fn disconnect(&self, name: &str) {
        self.pools.write().await.remove(name);
    }

    pub async fn disconnect_all(&self) {
        self.pools.write().await.clear();
    }

    pub async fn health_check_all(&self) -> HashMap<String, bool> {
        let pools = self.pools.read().await;
        let mut results = HashMap::new();
        for (name, pool) in pools.iter() {
            results.insert(name.clone(), pool.is_healthy().await);
        }
        results
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_config_defaults_are_sane() {
        let config = PoolConfig::default();
        assert_eq!(config.min_connections, 2);
        assert_eq!(config.max_connections, 10);
        assert!(config.min_connections <= config.max_connections);
    }

    #[test]
    fn database_config_new_infers_type_from_url() {
        let config = DatabaseConfig::new("postgres://localhost/db").unwrap();
        assert_eq!(config.db_type, DatabaseType::Postgres);
        assert_eq!(config.url, "postgres://localhost/db");
        assert!(config.database_name.is_none());
    }

    #[test]
    fn database_config_new_rejects_unsupported_scheme() {
        assert!(DatabaseConfig::new("ftp://localhost/db").is_err());
    }

    #[test]
    fn with_database_name_sets_name() {
        let config = DatabaseConfig::new("sqlite::memory:")
            .unwrap()
            .with_database_name("app_db");
        assert_eq!(config.database_name.as_deref(), Some("app_db"));
    }

    #[test]
    fn with_pool_overrides_default_pool_settings() {
        let custom_pool = PoolConfig {
            min_connections: 1,
            max_connections: 5,
            connect_timeout_secs: 10,
            idle_timeout_secs: 60,
            max_lifetime_secs: 300,
        };
        let config = DatabaseConfig::new("sqlite::memory:")
            .unwrap()
            .with_pool(custom_pool.clone());
        assert_eq!(config.pool.max_connections, 5);
    }

    #[test]
    fn from_env_or_reads_the_named_variable() {
        let key = "SYNTARA_TEST_DATABASE_URL_FROM_ENV_OR";
        std::env::set_var(key, "sqlite::memory:");
        let config = DatabaseConfig::from_env_or(key).unwrap();
        assert_eq!(config.db_type, DatabaseType::SQLite);
        std::env::remove_var(key);
    }

    #[test]
    fn from_env_or_errors_when_variable_is_unset() {
        let key = "SYNTARA_TEST_DATABASE_URL_DOES_NOT_EXIST";
        std::env::remove_var(key);
        assert!(DatabaseConfig::from_env_or(key).is_err());
    }
}
