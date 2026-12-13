//! The single import most code using the ORM needs:
//! `use syntara_orm::prelude::*;`
//!
//! Brings in the `Model`/`SoftDelete` traits together with `#[derive(Model)]`,
//! the query builder and its `Value`, schema/migration/seeder types,
//! connection types, the error type, and `#[async_trait]` for implementing
//! `Migration` and `Seeder`.

pub use crate::connection::{connect, ConnectionPool, DatabaseConfig};
pub use crate::migration::{Migration, MigrationRunner};
pub use crate::model::{Model, SoftDelete};
pub use crate::query::{OrderDirection, PaginatedResult, QueryBuilder, Value};
pub use crate::schema::{Schema, TableBuilder};
pub use crate::seeder::{Seeder, SeederRunner};
pub use crate::{DatabaseType, OrmError, OrmResult};
pub use async_trait::async_trait;
pub use syntara_macros::{model, Model};
