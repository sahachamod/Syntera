//! Integration tests for the `Model`/`SoftDelete` defaults against a real
//! PostgreSQL server.
//!
//! These only run when `SYNTARA_TEST_POSTGRES_URL` is set, for example:
//!
//! ```text
//! docker run -d --rm --name syntara-test-postgres -p 127.0.0.1:55491:5432 \
//!     -e POSTGRES_PASSWORD=syntara_test -e POSTGRES_DB=syntara_test postgres:17-alpine
//! SYNTARA_TEST_POSTGRES_URL=postgres://postgres:syntara_test@127.0.0.1:55491/syntara_test \
//!     cargo test -p syntara-orm --test postgres_integration
//! ```
//!
//! Without the variable every test returns early, so `cargo test` stays
//! self-contained on machines without a database.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use syntara_orm::connection::connect;
use syntara_orm::drivers::postgres::PostgresDriver;
use syntara_orm::drivers::{DatabaseDriver, DatabaseValue};
use syntara_orm::{ConnectionPool, DatabaseConfig, Model, OrmError, OrmResult, Schema, SoftDelete};
use uuid::Uuid;

async fn pool() -> Option<ConnectionPool> {
    let url = std::env::var("SYNTARA_TEST_POSTGRES_URL").ok()?;
    let config = DatabaseConfig::new(&url).expect("postgres url should parse");
    Some(connect(&config).await.expect("should connect to postgres"))
}

/// A UUID-keyed model with soft deletes, implemented by hand.
/// (`syntara_macros::model` sets `uuid_primary_key` the same way for a
/// `Uuid` key field.)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct PgPost {
    id: Uuid,
    title: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

impl Model for PgPost {
    fn table_name() -> &'static str {
        "syntara_pg_posts"
    }

    fn fillable() -> &'static [&'static str] {
        &["title"]
    }

    fn uuid_primary_key() -> bool {
        true
    }

    fn from_json(data: JsonValue) -> OrmResult<Self> {
        Ok(serde_json::from_value(data)?)
    }

    fn to_json(&self) -> OrmResult<JsonValue> {
        Ok(serde_json::to_value(self)?)
    }
}

impl SoftDelete for PgPost {}

/// An integer-keyed model (`BIGSERIAL`), implemented by hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct PgTag {
    id: i64,
    name: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Model for PgTag {
    fn table_name() -> &'static str {
        "syntara_pg_tags"
    }

    fn fillable() -> &'static [&'static str] {
        &["name"]
    }

    fn from_json(data: JsonValue) -> OrmResult<Self> {
        Ok(serde_json::from_value(data)?)
    }

    fn to_json(&self) -> OrmResult<JsonValue> {
        Ok(serde_json::to_value(self)?)
    }
}

async fn recreate_posts(pool: &ConnectionPool) {
    let mut schema = Schema::new(pool.clone());
    schema.drop_table_if_exists(PgPost::table_name());
    schema.create_table(PgPost::table_name(), |table| {
        table.uuid_id();
        table.string("title", 255);
        table.timestamps();
        table.soft_deletes();
    });
    schema.execute().await.expect("create posts table");
}

async fn recreate_tags(pool: &ConnectionPool) {
    let mut schema = Schema::new(pool.clone());
    schema.drop_table_if_exists(PgTag::table_name());
    schema.create_table(PgTag::table_name(), |table| {
        table.id();
        table.string("name", 255);
        table.timestamps();
    });
    schema.execute().await.expect("create tags table");
}

#[tokio::test]
async fn uuid_model_crud_roundtrip_on_postgres() {
    let Some(pool) = pool().await else { return };
    recreate_posts(&pool).await;

    // create: the framework-managed timestamps must be sent as timestamptz.
    let post = PgPost::create(&pool, json!({"title": "Hello"}))
        .await
        .expect("create should insert a row");
    assert_eq!(post.title, "Hello");
    assert!(post.deleted_at.is_none());

    // find: by a typed Uuid and by its string form (e.g. from `Path<String>`).
    let by_uuid = PgPost::find(&pool, post.id).await.expect("find by Uuid");
    assert_eq!(by_uuid, post);
    let by_str = PgPost::find(&pool, post.id.to_string())
        .await
        .expect("find by uuid string");
    assert_eq!(by_str.id, post.id);

    // update
    let updated = PgPost::update_record(&pool, post.id, json!({"title": "Edited"}))
        .await
        .expect("update should succeed");
    assert_eq!(updated.title, "Edited");
    assert!(updated.updated_at >= post.updated_at);

    assert_eq!(PgPost::count(&pool).await.unwrap(), 1);
    assert!(PgPost::exists(&pool, post.id).await.unwrap());
    assert!(PgPost::all(&pool).await.unwrap().len() == 1);

    // soft delete writes a timestamptz; restore writes NULL into it.
    PgPost::soft_delete(&pool, post.id)
        .await
        .expect("soft delete");
    let trashed = PgPost::find(&pool, post.id).await.unwrap();
    assert!(trashed.deleted_at.is_some());
    PgPost::restore(&pool, post.id).await.expect("restore");
    let restored = PgPost::find(&pool, post.id).await.unwrap();
    assert!(restored.deleted_at.is_none());

    // delete
    PgPost::delete_record(&pool, post.id).await.expect("delete");
    assert!(matches!(
        PgPost::find(&pool, post.id).await,
        Err(OrmError::NotFound)
    ));
}

#[tokio::test]
async fn integer_model_crud_roundtrip_on_postgres() {
    let Some(pool) = pool().await else { return };
    recreate_tags(&pool).await;

    let tag = PgTag::create(&pool, json!({"name": "rust"}))
        .await
        .expect("create should insert a row");
    assert!(tag.id > 0);

    let found = PgTag::find(&pool, tag.id).await.expect("find by id");
    assert_eq!(found, tag);

    let updated = PgTag::update_record(&pool, tag.id, json!({"name": "axum"}))
        .await
        .expect("update");
    assert_eq!(updated.name, "axum");

    PgTag::delete_record(&pool, tag.id).await.expect("delete");
    assert!(!PgTag::exists(&pool, tag.id).await.unwrap());
}

#[tokio::test]
async fn soft_delete_scope_plus_where_binds_the_right_placeholders() {
    let Some(pool) = pool().await else { return };
    // Separate table so this test can run in parallel with the CRUD test.
    let mut schema = Schema::new(pool.clone());
    schema.drop_table_if_exists("syntara_pg_scoped");
    schema.create_table("syntara_pg_scoped", |table| {
        table.id();
        table.string("title", 255);
        table.soft_deletes();
    });
    schema.raw(
        "INSERT INTO syntara_pg_scoped (title, deleted_at) VALUES \
         ('kept', NULL), ('trashed', NOW()), ('other', NULL)",
    );
    schema.execute().await.expect("seed table");

    // `IS NULL` takes no bound value, so the `title = ...` that follows must
    // be `$1`, not `$2`.
    let (sql, params) = syntara_orm::QueryBuilder::new()
        .table("syntara_pg_scoped")
        .where_null("deleted_at")
        .where_eq("title", "kept")
        .build_sql();
    assert_eq!(
        sql,
        "SELECT * FROM syntara_pg_scoped WHERE deleted_at IS NULL AND title = $1"
    );

    let params: Vec<DatabaseValue> = params.iter().map(DatabaseValue::from).collect();
    let driver = PostgresDriver::new(pool.as_postgres().unwrap().clone());
    let rows = driver
        .fetch_all(&sql, &params)
        .await
        .expect("query should run");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get_string("title").as_deref(), Some("kept"));
}
