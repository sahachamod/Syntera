pub mod connection;
pub mod drivers;
pub mod migration;
pub mod model;
pub mod query;
pub mod schema;
pub mod seeder;

pub use connection::{ConnectionManager, ConnectionPool, DatabaseConfig, HealthCheck, PoolConfig};
pub use drivers::{DatabaseDriver, DatabaseRow, DatabaseValue, TransactionHandle};
pub use migration::{Migration, MigrationRunner, MigrationStatus};
pub use model::{Model, Relation, SoftDelete};
pub use query::{OrderDirection, PaginatedResult, QueryBuilder};
pub use schema::{ColumnBuilder, ForeignKeyAction, Schema, TableBuilder};
pub use seeder::{Factory, Seeder, SeederRunner};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseType {
    Postgres,
    MySQL,
    SQLite,
    MongoDB,
    Redis,
}

impl DatabaseType {
    pub fn from_url(url: &str) -> Result<Self, OrmError> {
        if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            Ok(Self::Postgres)
        } else if url.starts_with("mysql://") || url.starts_with("mariadb://") {
            Ok(Self::MySQL)
        } else if url.starts_with("sqlite://") || url.starts_with("sqlite:") {
            Ok(Self::SQLite)
        } else if url.starts_with("mongodb://") || url.starts_with("mongodb+srv://") {
            Ok(Self::MongoDB)
        } else if url.starts_with("redis://") || url.starts_with("rediss://") {
            Ok(Self::Redis)
        } else {
            Err(OrmError::UnsupportedDatabase(url.to_string()))
        }
    }
}

impl std::fmt::Display for DatabaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Postgres => write!(f, "PostgreSQL"),
            Self::MySQL => write!(f, "MySQL"),
            Self::SQLite => write!(f, "SQLite"),
            Self::MongoDB => write!(f, "MongoDB"),
            Self::Redis => write!(f, "Redis"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OrmError {
    #[error("Database connection failed: {0}")]
    ConnectionFailed(String),

    #[error("Query execution failed: {0}")]
    QueryFailed(String),

    #[error("Record not found")]
    NotFound,

    #[error("Unsupported database URL scheme: {0}")]
    UnsupportedDatabase(String),

    #[error("Migration failed: {0}")]
    MigrationFailed(String),

    #[error("Schema error: {0}")]
    SchemaError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Transaction error: {0}")]
    TransactionError(String),

    #[error("Driver error: {0}")]
    DriverError(String),

    #[error("Pool exhausted: no available connections")]
    PoolExhausted,

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),

    #[error(transparent)]
    Mongo(#[from] mongodb::error::Error),

    #[error(transparent)]
    Redis(#[from] redis::RedisError),

    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),
}

pub type OrmResult<T> = Result<T, OrmError>;
