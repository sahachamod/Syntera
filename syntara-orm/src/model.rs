use async_trait::async_trait;
use serde_json::Value as JsonValue;

use crate::connection::ConnectionPool;
use crate::drivers::mysql::MySqlDriver;
use crate::drivers::postgres::PostgresDriver;
use crate::drivers::sqlite::SqliteDriver;
use crate::drivers::{DatabaseDriver, DatabaseRow, DatabaseValue, QueryResult};
use crate::query::{QueryBuilder, Value};
use crate::{OrmError, OrmResult};

fn to_database_value(value: &Value) -> DatabaseValue {
    DatabaseValue::from(value)
}

fn unsupported_backend() -> OrmError {
    OrmError::DriverError("Model operations are only supported for SQL databases".into())
}

async fn execute_sql(pool: &ConnectionPool, sql: &str, params: &[Value]) -> OrmResult<QueryResult> {
    let params: Vec<DatabaseValue> = params.iter().map(to_database_value).collect();
    match pool {
        ConnectionPool::Postgres(p) => PostgresDriver::new(p.clone()).execute(sql, &params).await,
        ConnectionPool::MySQL(p) => MySqlDriver::new(p.clone()).execute(sql, &params).await,
        ConnectionPool::SQLite(p) => SqliteDriver::new(p.clone()).execute(sql, &params).await,
        _ => Err(unsupported_backend()),
    }
}

async fn fetch_one_row(
    pool: &ConnectionPool,
    sql: &str,
    params: &[Value],
) -> OrmResult<DatabaseRow> {
    let params: Vec<DatabaseValue> = params.iter().map(to_database_value).collect();
    match pool {
        ConnectionPool::Postgres(p) => PostgresDriver::new(p.clone()).fetch_one(sql, &params).await,
        ConnectionPool::MySQL(p) => MySqlDriver::new(p.clone()).fetch_one(sql, &params).await,
        ConnectionPool::SQLite(p) => SqliteDriver::new(p.clone()).fetch_one(sql, &params).await,
        _ => Err(unsupported_backend()),
    }
}

async fn fetch_optional_row(
    pool: &ConnectionPool,
    sql: &str,
    params: &[Value],
) -> OrmResult<Option<DatabaseRow>> {
    let params: Vec<DatabaseValue> = params.iter().map(to_database_value).collect();
    match pool {
        ConnectionPool::Postgres(p) => {
            PostgresDriver::new(p.clone())
                .fetch_optional(sql, &params)
                .await
        }
        ConnectionPool::MySQL(p) => {
            MySqlDriver::new(p.clone())
                .fetch_optional(sql, &params)
                .await
        }
        ConnectionPool::SQLite(p) => {
            SqliteDriver::new(p.clone())
                .fetch_optional(sql, &params)
                .await
        }
        _ => Err(unsupported_backend()),
    }
}

async fn fetch_all_rows(
    pool: &ConnectionPool,
    sql: &str,
    params: &[Value],
) -> OrmResult<Vec<DatabaseRow>> {
    let params: Vec<DatabaseValue> = params.iter().map(to_database_value).collect();
    match pool {
        ConnectionPool::Postgres(p) => PostgresDriver::new(p.clone()).fetch_all(sql, &params).await,
        ConnectionPool::MySQL(p) => MySqlDriver::new(p.clone()).fetch_all(sql, &params).await,
        ConnectionPool::SQLite(p) => SqliteDriver::new(p.clone()).fetch_all(sql, &params).await,
        _ => Err(unsupported_backend()),
    }
}

#[derive(Debug, Clone)]
pub enum Relation {
    HasOne {
        related_model: String,
        foreign_key: String,
        local_key: String,
    },
    HasMany {
        related_model: String,
        foreign_key: String,
        local_key: String,
    },
    BelongsTo {
        related_model: String,
        foreign_key: String,
        owner_key: String,
    },
    BelongsToMany {
        related_model: String,
        pivot_table: String,
        foreign_pivot_key: String,
        related_pivot_key: String,
    },
}

/// Defines an ORM record type: its table, primary key, mass-assignable fields,
/// and JSON (de)serialization.
///
/// The default method bodies (`find`, `all`, `create`, `update_record`,
/// `delete_record`, `count`) build SQL via [`QueryBuilder`] and execute it
/// against the given connection. They support Postgres, MySQL and SQLite;
/// calling them with a `ConnectionPool::Mongo` or `ConnectionPool::Redis` pool
/// returns [`OrmError::DriverError`], since those backends don't speak SQL.
///
/// `create`/`update_record` return the row as actually persisted: on Postgres
/// via `RETURNING *`, and on MySQL/SQLite by re-reading the row after the
/// write (by primary key, or the driver's last-insert-id for auto-increment
/// keys), so server-side defaults and generated columns are reflected in the
/// returned value.
///
/// `created_at`/`updated_at`/`deleted_at` are written as timestamps (native
/// `TIMESTAMPTZ` on Postgres). For models with a UUID primary key, set
/// [`Model::uuid_primary_key`] (`syntara_macros::model` does this for a
/// `Uuid` key field): `create` then generates the key when the data has none, and
/// string ids passed to `find`/`update_record`/`delete_record` are bound as
/// UUIDs, which Postgres requires for `UUID` columns.
#[async_trait]
pub trait Model: Send + Sync + Sized {
    fn table_name() -> &'static str;
    fn primary_key() -> &'static str {
        "id"
    }
    /// Whether the primary key is a UUID (rather than an integer or text).
    fn uuid_primary_key() -> bool {
        false
    }
    fn fillable() -> &'static [&'static str];
    fn hidden() -> &'static [&'static str] {
        &[]
    }
    fn timestamps() -> bool {
        true
    }
    fn relations() -> Vec<(&'static str, Relation)> {
        Vec::new()
    }

    fn from_json(data: JsonValue) -> OrmResult<Self>;
    fn to_json(&self) -> OrmResult<JsonValue>;

    fn query() -> QueryBuilder {
        QueryBuilder::new().table(Self::table_name())
    }

    /// Converts an id given to `find`/`update_record`/`delete_record` into the
    /// value bound for the primary key: for a UUID key, a string that parses
    /// as a UUID (e.g. from a `Path<String>` extractor) becomes [`Value::Uuid`].
    fn key_value(id: Value) -> Value {
        match id {
            Value::String(s) if Self::uuid_primary_key() => match uuid::Uuid::parse_str(&s) {
                Ok(u) => Value::Uuid(u),
                Err(_) => Value::String(s),
            },
            other => other,
        }
    }

    async fn find(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<Self> {
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), Self::key_value(id.into()))
            .limit(1)
            .build_sql();

        match fetch_optional_row(pool, &sql, &params).await? {
            Some(row) => Self::from_json(row.to_json()),
            None => Err(OrmError::NotFound),
        }
    }

    async fn find_or_fail(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<Self> {
        Self::find(pool, id).await
    }

    async fn all(pool: &ConnectionPool) -> OrmResult<Vec<Self>> {
        let (sql, params) = Self::query().for_database(pool.db_type()).build_sql();
        let rows = fetch_all_rows(pool, &sql, &params).await?;
        rows.into_iter()
            .map(|row| Self::from_json(row.to_json()))
            .collect()
    }

    async fn create(pool: &ConnectionPool, data: JsonValue) -> OrmResult<Self> {
        let obj = data
            .as_object()
            .ok_or_else(|| OrmError::ValidationError("Expected JSON object".into()))?;

        let fillable = Self::fillable();
        let mut insert_data = Vec::new();

        for (key, val) in obj {
            if fillable.contains(&key.as_str()) {
                insert_data.push((key.clone(), json_to_value(val)));
            }
        }

        // Bind a supplied key with its proper type, or generate a UUID key:
        // MySQL/SQLite have no default for `Schema::uuid_id` columns.
        let pk = Self::primary_key();
        if let Some(entry) = insert_data.iter_mut().find(|(k, _)| k == pk) {
            entry.1 = Self::key_value(std::mem::replace(&mut entry.1, Value::Null));
        } else if Self::uuid_primary_key() {
            insert_data.push((pk.to_string(), Value::Uuid(uuid::Uuid::new_v4())));
        }
        let key = insert_data
            .iter()
            .find(|(k, v)| k == pk && !v.is_null())
            .map(|(_, v)| v.clone());

        if Self::timestamps() {
            let now = Value::DateTime(chrono::Utc::now());
            insert_data.push(("created_at".to_string(), now.clone()));
            insert_data.push(("updated_at".to_string(), now));
        }

        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .insert(insert_data)
            .build_sql();

        match pool {
            ConnectionPool::Postgres(_) => {
                let row = fetch_one_row(pool, &sql, &params).await?;
                Self::from_json(row.to_json())
            }
            ConnectionPool::MySQL(_) | ConnectionPool::SQLite(_) => {
                let result = execute_sql(pool, &sql, &params).await?;
                // Re-read by the key we inserted, else by the auto-increment
                // id (MySQL reports 0 when the table has none).
                match (key, result.last_insert_id) {
                    (Some(key), _) => Self::find(pool, key).await,
                    (None, Some(id)) if id != 0 => Self::find(pool, id).await,
                    _ => Self::from_json(data),
                }
            }
            _ => Err(unsupported_backend()),
        }
    }

    async fn update_record(
        pool: &ConnectionPool,
        id: impl Into<Value> + Send,
        data: JsonValue,
    ) -> OrmResult<Self> {
        let id = Self::key_value(id.into());
        let obj = data
            .as_object()
            .ok_or_else(|| OrmError::ValidationError("Expected JSON object".into()))?;

        let fillable = Self::fillable();
        let mut update_data = Vec::new();

        for (key, val) in obj {
            if fillable.contains(&key.as_str()) {
                update_data.push((key.clone(), json_to_value(val)));
            }
        }

        if Self::timestamps() {
            update_data.push((
                "updated_at".to_string(),
                Value::DateTime(chrono::Utc::now()),
            ));
        }

        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), id.clone())
            .update(update_data)
            .build_sql();

        match pool {
            ConnectionPool::Postgres(_) => match fetch_optional_row(pool, &sql, &params).await? {
                Some(row) => Self::from_json(row.to_json()),
                None => Err(OrmError::NotFound),
            },
            ConnectionPool::MySQL(_) | ConnectionPool::SQLite(_) => {
                execute_sql(pool, &sql, &params).await?;
                Self::find(pool, id).await
            }
            _ => Err(unsupported_backend()),
        }
    }

    async fn delete_record(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), Self::key_value(id.into()))
            .delete()
            .build_sql();

        let result = execute_sql(pool, &sql, &params).await?;
        if result.rows_affected == 0 {
            Err(OrmError::NotFound)
        } else {
            Ok(())
        }
    }

    async fn count(pool: &ConnectionPool) -> OrmResult<u64> {
        let (sql, params) = Self::query().for_database(pool.db_type()).build_count_sql();
        let row = fetch_one_row(pool, &sql, &params).await?;
        Ok(row.get_i64("count").unwrap_or(0) as u64)
    }

    async fn exists(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<bool> {
        match Self::find(pool, id).await {
            Ok(_) => Ok(true),
            Err(OrmError::NotFound) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn with_relations(relations: &[&str]) -> QueryBuilder {
        let _ = relations;
        Self::query()
    }

    fn to_filtered_json(&self) -> OrmResult<JsonValue> {
        let mut json = self.to_json()?;
        if let Some(obj) = json.as_object_mut() {
            for field in Self::hidden() {
                obj.remove(*field);
            }
        }
        Ok(json)
    }
}

#[async_trait]
pub trait SoftDelete: Model {
    fn deleted_at_column() -> &'static str {
        "deleted_at"
    }

    async fn soft_delete(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), Self::key_value(id.into()))
            .update(vec![(
                Self::deleted_at_column().to_string(),
                Value::DateTime(chrono::Utc::now()),
            )])
            .build_sql();
        execute_sql(pool, &sql, &params).await?;
        Ok(())
    }

    async fn restore(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        // `Value::Null` renders as a `NULL` literal, which Postgres accepts for
        // a TIMESTAMPTZ column (a NULL bound as text would be rejected).
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), Self::key_value(id.into()))
            .update(vec![(Self::deleted_at_column().to_string(), Value::Null)])
            .build_sql();
        execute_sql(pool, &sql, &params).await?;
        Ok(())
    }

    fn without_trashed() -> QueryBuilder {
        Self::query().where_null(Self::deleted_at_column())
    }

    fn with_trashed() -> QueryBuilder {
        Self::query()
    }

    fn only_trashed() -> QueryBuilder {
        Self::query().where_not_null(Self::deleted_at_column())
    }

    async fn force_delete(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        Self::delete_record(pool, id).await
    }
}

fn json_to_value(json: &serde_json::Value) -> Value {
    match json {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(f) = n.as_f64() {
                Value::Float(f)
            } else {
                Value::String(n.to_string())
            }
        }
        serde_json::Value::String(s) => Value::String(s.clone()),
        other => Value::Json(other.clone()),
    }
}
