use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::connection::ConnectionPool;
use crate::schema::Schema;
use crate::{OrmError, OrmResult};

const MIGRATIONS_TABLE: &str = "_syntara_migrations";

/// A single reversible schema change, identified by a sortable `version` string
/// (migrations run in ascending version order) and applied/reverted via
/// [`MigrationRunner`].
#[async_trait]
pub trait Migration: Send + Sync {
    fn version(&self) -> &str;
    fn name(&self) -> &str;
    async fn up(&self, schema: &mut Schema) -> OrmResult<()>;
    async fn down(&self, schema: &mut Schema) -> OrmResult<()>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationStatus {
    pub version: String,
    pub name: String,
    pub ran_at: Option<DateTime<Utc>>,
    pub batch: Option<i32>,
    pub pending: bool,
}

/// Tracks and runs a set of [`Migration`]s against a connection, recording which
/// versions have run in a `_syntara_migrations` table. Supports Postgres, MySQL
/// and SQLite.
pub struct MigrationRunner {
    pool: ConnectionPool,
    migrations: Vec<Box<dyn Migration>>,
}

impl MigrationRunner {
    pub fn new(pool: ConnectionPool) -> Self {
        Self {
            pool,
            migrations: Vec::new(),
        }
    }

    pub fn add_migration(mut self, migration: Box<dyn Migration>) -> Self {
        self.migrations.push(migration);
        self.migrations.sort_by(|a, b| a.version().cmp(b.version()));
        self
    }

    pub fn add_migrations(mut self, migrations: Vec<Box<dyn Migration>>) -> Self {
        self.migrations.extend(migrations);
        self.migrations.sort_by(|a, b| a.version().cmp(b.version()));
        self
    }

    pub async fn ensure_migrations_table(&self) -> OrmResult<()> {
        let sql = format!(
            "CREATE TABLE IF NOT EXISTS {MIGRATIONS_TABLE} (
                id SERIAL PRIMARY KEY,
                version VARCHAR(14) NOT NULL UNIQUE,
                name VARCHAR(255) NOT NULL,
                batch INTEGER NOT NULL,
                ran_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
            )"
        );

        match &self.pool {
            ConnectionPool::Postgres(pool) => {
                sqlx::query(&sql)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::MySQL(pool) => {
                let mysql_sql = sql
                    .replace("SERIAL", "INT AUTO_INCREMENT")
                    .replace("TIMESTAMP WITH TIME ZONE", "TIMESTAMP");
                sqlx::query(&mysql_sql)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::SQLite(pool) => {
                let sqlite_sql = sql
                    .replace("SERIAL PRIMARY KEY", "INTEGER PRIMARY KEY AUTOINCREMENT")
                    .replace("VARCHAR(14)", "TEXT")
                    .replace("VARCHAR(255)", "TEXT")
                    .replace(
                        "TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP",
                        "TEXT DEFAULT (datetime('now'))",
                    );
                sqlx::query(&sqlite_sql)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            _ => {
                return Err(OrmError::MigrationFailed(
                    "Migrations are only supported for SQL databases".into(),
                ));
            }
        }

        Ok(())
    }

    async fn get_ran_versions(&self) -> OrmResult<Vec<String>> {
        Ok(self
            .get_ran_migrations()
            .await?
            .into_iter()
            .map(|(version, _batch)| version)
            .collect())
    }

    /// Returns `(version, batch)` for every migration recorded as having run,
    /// ordered by version.
    async fn get_ran_migrations(&self) -> OrmResult<Vec<(String, i32)>> {
        let sql = format!("SELECT version, batch FROM {MIGRATIONS_TABLE} ORDER BY version ASC");

        match &self.pool {
            ConnectionPool::Postgres(pool) => sqlx::query_as(&sql)
                .fetch_all(pool)
                .await
                .map_err(|e| OrmError::MigrationFailed(e.to_string())),
            ConnectionPool::MySQL(pool) => sqlx::query_as(&sql)
                .fetch_all(pool)
                .await
                .map_err(|e| OrmError::MigrationFailed(e.to_string())),
            ConnectionPool::SQLite(pool) => sqlx::query_as(&sql)
                .fetch_all(pool)
                .await
                .map_err(|e| OrmError::MigrationFailed(e.to_string())),
            _ => Err(OrmError::MigrationFailed(
                "Migrations are only supported for SQL databases".into(),
            )),
        }
    }

    async fn get_last_batch(&self) -> OrmResult<i32> {
        let sql = format!("SELECT COALESCE(MAX(batch), 0) FROM {MIGRATIONS_TABLE}");

        match &self.pool {
            ConnectionPool::Postgres(pool) => {
                let (batch,): (i32,) = sqlx::query_as(&sql)
                    .fetch_one(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
                Ok(batch)
            }
            ConnectionPool::MySQL(pool) => {
                let (batch,): (i32,) = sqlx::query_as(&sql)
                    .fetch_one(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
                Ok(batch)
            }
            ConnectionPool::SQLite(pool) => {
                let (batch,): (i32,) = sqlx::query_as(&sql)
                    .fetch_one(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
                Ok(batch)
            }
            _ => Err(OrmError::MigrationFailed(
                "Migrations are only supported for SQL databases".into(),
            )),
        }
    }

    async fn record_migration(&self, version: &str, name: &str, batch: i32) -> OrmResult<()> {
        let sql =
            format!("INSERT INTO {MIGRATIONS_TABLE} (version, name, batch) VALUES ($1, $2, $3)");

        match &self.pool {
            ConnectionPool::Postgres(pool) => {
                sqlx::query(&sql)
                    .bind(version)
                    .bind(name)
                    .bind(batch)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::MySQL(pool) => {
                let mysql_sql = sql.replace("$1", "?").replace("$2", "?").replace("$3", "?");
                sqlx::query(&mysql_sql)
                    .bind(version)
                    .bind(name)
                    .bind(batch)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::SQLite(pool) => {
                let sqlite_sql = sql.replace("$1", "?").replace("$2", "?").replace("$3", "?");
                sqlx::query(&sqlite_sql)
                    .bind(version)
                    .bind(name)
                    .bind(batch)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn remove_migration_record(&self, version: &str) -> OrmResult<()> {
        let sql = format!("DELETE FROM {MIGRATIONS_TABLE} WHERE version = $1");

        match &self.pool {
            ConnectionPool::Postgres(pool) => {
                sqlx::query(&sql)
                    .bind(version)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::MySQL(pool) => {
                let mysql_sql = sql.replace("$1", "?");
                sqlx::query(&mysql_sql)
                    .bind(version)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            ConnectionPool::SQLite(pool) => {
                let sqlite_sql = sql.replace("$1", "?");
                sqlx::query(&sqlite_sql)
                    .bind(version)
                    .execute(pool)
                    .await
                    .map_err(|e| OrmError::MigrationFailed(e.to_string()))?;
            }
            _ => {}
        }

        Ok(())
    }

    /// Runs every migration that has not yet been recorded, in version order,
    /// each as its own batch entry. Returns the `"version (name)"` labels of the
    /// migrations that ran; an empty `Vec` means everything was already applied.
    pub async fn run_pending(&self) -> OrmResult<Vec<String>> {
        self.ensure_migrations_table().await?;
        let ran = self.get_ran_versions().await?;
        let batch = self.get_last_batch().await? + 1;
        let mut executed = Vec::new();

        for migration in &self.migrations {
            if !ran.contains(&migration.version().to_string()) {
                let mut schema = Schema::new(self.pool.clone());
                migration.up(&mut schema).await.map_err(|e| {
                    OrmError::MigrationFailed(format!(
                        "Migration {} ({}) failed: {e}",
                        migration.version(),
                        migration.name()
                    ))
                })?;

                schema.execute().await?;
                self.record_migration(migration.version(), migration.name(), batch)
                    .await?;
                executed.push(format!("{} ({})", migration.version(), migration.name()));
            }
        }

        Ok(executed)
    }

    /// Reverts up to `steps` of the most recently applied migrations, most
    /// recent first, by running their `down` and removing their migration record.
    pub async fn rollback(&self, steps: u32) -> OrmResult<Vec<String>> {
        self.ensure_migrations_table().await?;
        let ran = self.get_ran_versions().await?;
        let mut rolled_back = Vec::new();

        let to_rollback: Vec<&Box<dyn Migration>> = self
            .migrations
            .iter()
            .rev()
            .filter(|m| ran.contains(&m.version().to_string()))
            .take(steps as usize)
            .collect();

        for migration in to_rollback {
            let mut schema = Schema::new(self.pool.clone());
            migration.down(&mut schema).await?;
            schema.execute().await?;
            self.remove_migration_record(migration.version()).await?;
            rolled_back.push(format!("{} ({})", migration.version(), migration.name()));
        }

        Ok(rolled_back)
    }

    pub async fn reset(&self) -> OrmResult<Vec<String>> {
        let ran = self.get_ran_versions().await.unwrap_or_default();
        self.rollback(ran.len() as u32).await
    }

    pub async fn refresh(&self) -> OrmResult<(Vec<String>, Vec<String>)> {
        let rolled_back = self.reset().await?;
        let migrated = self.run_pending().await?;
        Ok((rolled_back, migrated))
    }

    /// Reports, for every registered migration, whether it has run and (if so) when.
    /// Reports, for every registered migration, whether it has run and (if
    /// so) in which batch. `ran_at` is not populated — the tracking table
    /// stores it, but reading it back portably across Postgres/MySQL/SQLite's
    /// different timestamp representations isn't implemented yet.
    pub async fn status(&self) -> OrmResult<Vec<MigrationStatus>> {
        self.ensure_migrations_table().await?;
        let ran: std::collections::HashMap<String, i32> =
            self.get_ran_migrations().await?.into_iter().collect();
        let mut statuses = Vec::new();

        for migration in &self.migrations {
            let batch = ran.get(migration.version()).copied();
            statuses.push(MigrationStatus {
                version: migration.version().to_string(),
                name: migration.name().to_string(),
                ran_at: None,
                batch,
                pending: batch.is_none(),
            });
        }

        Ok(statuses)
    }
}

pub fn generate_version() -> String {
    Utc::now().format("%Y%m%d%H%M%S").to_string()
}
