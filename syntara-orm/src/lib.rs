//! Multi-database ORM for Syntara: a SQL-aware [`query::QueryBuilder`], schema DSL
//! ([`schema::TableBuilder`] / [`schema::Schema`]), a [`migration::MigrationRunner`],
//! a [`model::Model`] trait for defining records, and connection pooling across
//! PostgreSQL, MySQL, SQLite, MongoDB and Redis via [`connection::ConnectionPool`].
//!
//! [`model::Model`]'s default CRUD methods execute real SQL against Postgres,
//! MySQL or SQLite connections; see the trait's own docs for details and for
//! the (currently unsupported) MongoDB/Redis case.
//!
//! Most code only needs `use syntara_orm::prelude::*;`, which includes
//! `#[derive(Model)]`.

// Lets `#[derive(Model)]`'s `::syntara_orm::...` paths resolve inside this crate.
extern crate self as syntara_orm;

pub mod connection;
pub mod drivers;
pub mod migration;
pub mod model;
pub mod prelude;
pub mod query;
pub mod schema;
pub mod seeder;

pub use connection::{ConnectionManager, ConnectionPool, DatabaseConfig, HealthCheck, PoolConfig};
pub use drivers::{DatabaseDriver, DatabaseRow, DatabaseValue, TransactionHandle};
pub use migration::{Migration, MigrationRunner, MigrationStatus};
pub use model::{Model, Relation, SoftDelete};
pub use query::{OrderDirection, PaginatedResult, QueryBuilder, Value};
pub use schema::{ColumnBuilder, ForeignKeyAction, Schema, TableBuilder};
pub use seeder::{Factory, Seeder, SeederRunner};
/// `#[derive(Model)]` and `#[model(...)]`; see [`Model`] for what they implement.
pub use syntara_macros::{model, Model};

/// Re-exports used by code that `syntara-macros` generates, so applications
/// don't need their own `serde`/`serde_json` dependencies for it. Not public API.
#[doc(hidden)]
pub mod __private {
    pub use serde;
    pub use serde_json;
}

use serde::{Deserialize, Serialize};

/// One of the database backends the ORM can connect to, as determined by a
/// connection URL's scheme (see [`DatabaseType::from_url`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseType {
    Postgres,
    MySQL,
    SQLite,
    MongoDB,
    Redis,
}

impl DatabaseType {
    /// Infers the database type from a connection URL's scheme, e.g.
    /// `postgres://`, `mysql://`, `sqlite:`, `mongodb://`, `redis://` (and their
    /// common aliases). Returns [`OrmError::UnsupportedDatabase`] for any other scheme.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_url_recognizes_every_supported_scheme() {
        assert_eq!(
            DatabaseType::from_url("postgres://u@h/db").unwrap(),
            DatabaseType::Postgres
        );
        assert_eq!(
            DatabaseType::from_url("postgresql://u@h/db").unwrap(),
            DatabaseType::Postgres
        );
        assert_eq!(
            DatabaseType::from_url("mysql://u@h/db").unwrap(),
            DatabaseType::MySQL
        );
        assert_eq!(
            DatabaseType::from_url("mariadb://u@h/db").unwrap(),
            DatabaseType::MySQL
        );
        assert_eq!(
            DatabaseType::from_url("sqlite://db.sqlite").unwrap(),
            DatabaseType::SQLite
        );
        assert_eq!(
            DatabaseType::from_url("sqlite::memory:").unwrap(),
            DatabaseType::SQLite
        );
        assert_eq!(
            DatabaseType::from_url("mongodb://h/db").unwrap(),
            DatabaseType::MongoDB
        );
        assert_eq!(
            DatabaseType::from_url("mongodb+srv://h/db").unwrap(),
            DatabaseType::MongoDB
        );
        assert_eq!(
            DatabaseType::from_url("redis://h:6379").unwrap(),
            DatabaseType::Redis
        );
        assert_eq!(
            DatabaseType::from_url("rediss://h:6379").unwrap(),
            DatabaseType::Redis
        );
    }

    #[test]
    fn from_url_rejects_unknown_scheme() {
        let err = DatabaseType::from_url("oracle://h/db").unwrap_err();
        assert!(matches!(err, OrmError::UnsupportedDatabase(_)));
    }

    #[test]
    fn display_matches_human_readable_names() {
        assert_eq!(DatabaseType::Postgres.to_string(), "PostgreSQL");
        assert_eq!(DatabaseType::MySQL.to_string(), "MySQL");
        assert_eq!(DatabaseType::SQLite.to_string(), "SQLite");
        assert_eq!(DatabaseType::MongoDB.to_string(), "MongoDB");
        assert_eq!(DatabaseType::Redis.to_string(), "Redis");
    }
}
