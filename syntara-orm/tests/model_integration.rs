//! Integration tests for the `Model`/`SoftDelete` trait defaults against a real,
//! in-memory SQLite database — confirming the default CRUD methods actually
//! read and write rows rather than returning stub values.

use serde_json::{json, Value as JsonValue};
use syntara_orm::connection::connect;
use syntara_orm::{ConnectionPool, DatabaseConfig, Model, OrmError, OrmResult, Schema, SoftDelete};

#[derive(Debug, Clone, PartialEq)]
struct TestUser {
    id: Option<i64>,
    name: String,
    email: String,
    deleted_at: Option<String>,
}

impl Model for TestUser {
    fn table_name() -> &'static str {
        "users"
    }

    fn fillable() -> &'static [&'static str] {
        &["name", "email"]
    }

    fn from_json(data: JsonValue) -> OrmResult<Self> {
        Ok(Self {
            id: data.get("id").and_then(JsonValue::as_i64),
            name: data
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_string(),
            email: data
                .get("email")
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_string(),
            deleted_at: data
                .get("deleted_at")
                .and_then(JsonValue::as_str)
                .map(str::to_string),
        })
    }

    fn to_json(&self) -> OrmResult<JsonValue> {
        Ok(json!({
            "id": self.id,
            "name": self.name,
            "email": self.email,
            "deleted_at": self.deleted_at,
        }))
    }
}

impl SoftDelete for TestUser {}

async fn setup() -> ConnectionPool {
    let config = DatabaseConfig::new("sqlite::memory:").unwrap();
    let pool = connect(&config).await.unwrap();

    let mut schema = Schema::new(pool.clone());
    schema.create_table("users", |table| {
        table.id();
        table.string("name", 255);
        table.string("email", 255);
        table.timestamps();
        table.soft_deletes();
    });
    schema.execute().await.unwrap();

    pool
}

#[tokio::test]
async fn create_persists_a_real_row_and_assigns_an_id() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "Ada", "email": "ada@example.com"}))
        .await
        .unwrap();

    assert!(user.id.is_some());
    assert_eq!(user.name, "Ada");
    assert_eq!(user.email, "ada@example.com");
}

#[tokio::test]
async fn find_reads_back_the_created_row() {
    let pool = setup().await;
    let created = TestUser::create(
        &pool,
        json!({"name": "Grace", "email": "grace@example.com"}),
    )
    .await
    .unwrap();

    let found = TestUser::find(&pool, created.id.unwrap()).await.unwrap();
    assert_eq!(found, created);
}

#[tokio::test]
async fn find_missing_row_returns_not_found() {
    let pool = setup().await;
    let err = TestUser::find(&pool, 9999i64).await.unwrap_err();
    assert!(matches!(err, OrmError::NotFound));
}

#[tokio::test]
async fn all_returns_every_created_row() {
    let pool = setup().await;
    TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();
    TestUser::create(&pool, json!({"name": "B", "email": "b@x.com"}))
        .await
        .unwrap();

    let users = TestUser::all(&pool).await.unwrap();
    assert_eq!(users.len(), 2);
}

#[tokio::test]
async fn count_reflects_actual_row_count() {
    let pool = setup().await;
    assert_eq!(TestUser::count(&pool).await.unwrap(), 0);

    TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();
    TestUser::create(&pool, json!({"name": "B", "email": "b@x.com"}))
        .await
        .unwrap();
    assert_eq!(TestUser::count(&pool).await.unwrap(), 2);
}

#[tokio::test]
async fn exists_reflects_whether_the_row_is_present() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();

    assert!(TestUser::exists(&pool, user.id.unwrap()).await.unwrap());
    assert!(!TestUser::exists(&pool, 9999i64).await.unwrap());
}

#[tokio::test]
async fn update_record_persists_changes_and_returns_the_updated_row() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();

    let updated = TestUser::update_record(&pool, user.id.unwrap(), json!({"name": "A2"}))
        .await
        .unwrap();
    assert_eq!(updated.name, "A2");

    // Confirm the change is actually durable, not just echoed back.
    let refetched = TestUser::find(&pool, user.id.unwrap()).await.unwrap();
    assert_eq!(refetched.name, "A2");
}

#[tokio::test]
async fn delete_record_removes_the_row() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();

    TestUser::delete_record(&pool, user.id.unwrap())
        .await
        .unwrap();
    assert!(matches!(
        TestUser::find(&pool, user.id.unwrap()).await.unwrap_err(),
        OrmError::NotFound
    ));
}

#[tokio::test]
async fn delete_record_on_missing_row_returns_not_found() {
    let pool = setup().await;
    let err = TestUser::delete_record(&pool, 9999i64).await.unwrap_err();
    assert!(matches!(err, OrmError::NotFound));
}

#[tokio::test]
async fn soft_delete_hides_row_from_without_trashed_but_keeps_it_in_with_trashed() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();
    TestUser::soft_delete(&pool, user.id.unwrap())
        .await
        .unwrap();

    // The row must still physically exist — soft delete, not a real delete.
    assert!(TestUser::find(&pool, user.id.unwrap()).await.is_ok());

    let sqlite_pool = pool.as_sqlite().unwrap().clone();

    let (sql, params) = TestUser::without_trashed()
        .for_database(pool.db_type())
        .build_sql();
    let visible = run_count(&sqlite_pool, &sql, &params).await;
    assert_eq!(
        visible, 0,
        "soft-deleted row should be excluded by without_trashed"
    );

    let (sql, params) = TestUser::only_trashed()
        .for_database(pool.db_type())
        .build_sql();
    let trashed = run_count(&sqlite_pool, &sql, &params).await;
    assert_eq!(
        trashed, 1,
        "soft-deleted row should be included by only_trashed"
    );

    let (sql, params) = TestUser::with_trashed()
        .for_database(pool.db_type())
        .build_sql();
    let all_rows = run_count(&sqlite_pool, &sql, &params).await;
    assert_eq!(
        all_rows, 1,
        "with_trashed should include every row regardless of deleted_at"
    );
}

async fn run_count(
    pool: &sqlx::SqlitePool,
    sql: &str,
    params: &[syntara_orm::query::Value],
) -> usize {
    let mut query = sqlx::query(sql);
    for param in params {
        query = match param {
            syntara_orm::query::Value::String(s) => query.bind(s.clone()),
            syntara_orm::query::Value::Int(i) => query.bind(*i),
            _ => query,
        };
    }
    query.fetch_all(pool).await.unwrap().len()
}

#[tokio::test]
async fn restore_reverses_a_soft_delete() {
    let pool = setup().await;
    let user = TestUser::create(&pool, json!({"name": "A", "email": "a@x.com"}))
        .await
        .unwrap();

    TestUser::soft_delete(&pool, user.id.unwrap())
        .await
        .unwrap();
    TestUser::restore(&pool, user.id.unwrap()).await.unwrap();

    let restored = TestUser::find(&pool, user.id.unwrap()).await.unwrap();
    assert!(restored.deleted_at.is_none());
}
