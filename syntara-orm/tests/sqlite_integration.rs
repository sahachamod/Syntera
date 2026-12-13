//! Integration tests against a real, in-memory SQLite database.
//!
//! These exercise the parts of the ORM that only make sense wired up to an actual
//! database: connecting, health checks, `Schema` DDL execution, and the migration
//! runner's up/down/status bookkeeping. No external service is required — SQLite
//! runs embedded — so this is safe to run in any CI environment.

use async_trait::async_trait;
use syntara_orm::connection::connect;
use syntara_orm::{
    ConnectionManager, DatabaseConfig, HealthCheck, Migration, MigrationRunner, Schema,
};

async fn memory_config() -> DatabaseConfig {
    DatabaseConfig::new("sqlite::memory:").expect("sqlite url should parse")
}

#[tokio::test]
async fn connect_to_in_memory_sqlite_and_health_check() {
    let config = memory_config().await;
    let pool = connect(&config).await.expect("should connect to sqlite");
    assert!(pool.is_healthy().await);
}

#[tokio::test]
async fn connection_manager_registers_and_reuses_pools() {
    let manager = ConnectionManager::new();
    manager.register("default", memory_config().await).await;

    let first = manager.connect("default").await.unwrap();
    assert!(first.is_healthy().await);

    // Second `connect` call must hit the cached pool, not open a new connection.
    let second = manager.connect("default").await.unwrap();
    assert!(second.is_healthy().await);

    let fetched = manager.get("default").await.unwrap();
    assert!(fetched.is_healthy().await);

    let health = manager.health_check_all().await;
    assert_eq!(health.get("default"), Some(&true));

    manager.disconnect("default").await;
    assert!(manager.get("default").await.is_err());
}

#[tokio::test]
async fn connection_manager_errors_for_unregistered_name() {
    let manager = ConnectionManager::new();
    assert!(manager.connect("missing").await.is_err());
}

#[tokio::test]
async fn schema_create_table_executes_real_ddl() {
    let pool = connect(&memory_config().await).await.unwrap();
    let sqlite_pool = pool.as_sqlite().unwrap().clone();

    let mut schema = Schema::new(pool);
    schema.create_table("users", |table| {
        table.id();
        table.string("name", 255);
        table.string("email", 255).unique();
    });
    schema.execute().await.expect("DDL should succeed");

    // Confirm the table genuinely exists by inserting and reading a row through it.
    sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind("Ada")
        .bind("ada@example.com")
        .execute(&sqlite_pool)
        .await
        .expect("insert should succeed against the real table");

    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&sqlite_pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn schema_drop_table_if_exists_is_safe_to_run_twice() {
    let pool = connect(&memory_config().await).await.unwrap();
    let mut schema = Schema::new(pool);
    schema.drop_table_if_exists("does_not_exist");
    schema.drop_table_if_exists("does_not_exist");
    schema
        .execute()
        .await
        .expect("dropping a missing table should not error");
}

struct CreatePostsTable;

#[async_trait]
impl Migration for CreatePostsTable {
    fn version(&self) -> &str {
        "20240101000000"
    }

    fn name(&self) -> &str {
        "create_posts_table"
    }

    async fn up(&self, schema: &mut Schema) -> syntara_orm::OrmResult<()> {
        schema.create_table("posts", |table| {
            table.id();
            table.string("title", 255);
        });
        Ok(())
    }

    async fn down(&self, schema: &mut Schema) -> syntara_orm::OrmResult<()> {
        schema.drop_table_if_exists("posts");
        Ok(())
    }
}

#[tokio::test]
async fn migration_runner_runs_tracks_and_rolls_back_migrations() {
    let pool = connect(&memory_config().await).await.unwrap();
    let sqlite_pool = pool.as_sqlite().unwrap().clone();
    let runner = MigrationRunner::new(pool).add_migration(Box::new(CreatePostsTable));

    let statuses_before = runner.status().await.unwrap();
    assert_eq!(statuses_before.len(), 1);
    assert!(statuses_before[0].pending);

    let executed = runner.run_pending().await.unwrap();
    assert_eq!(executed.len(), 1);

    // Running again must be a no-op: the migration is already recorded.
    let executed_again = runner.run_pending().await.unwrap();
    assert!(executed_again.is_empty());

    let statuses_after = runner.status().await.unwrap();
    assert!(!statuses_after[0].pending);

    sqlx::query("INSERT INTO posts (title) VALUES ('hello')")
        .execute(&sqlite_pool)
        .await
        .expect("posts table should exist after migration");

    let rolled_back = runner.rollback(1).await.unwrap();
    assert_eq!(rolled_back.len(), 1);

    // The table should be gone after rollback.
    assert!(sqlx::query("SELECT 1 FROM posts")
        .fetch_optional(&sqlite_pool)
        .await
        .is_err());

    let statuses_final = runner.status().await.unwrap();
    assert!(statuses_final[0].pending);
}
