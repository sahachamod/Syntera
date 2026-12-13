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
    match value {
        Value::Null => DatabaseValue::Null,
        Value::Bool(b) => DatabaseValue::Bool(*b),
        Value::Int(i) => DatabaseValue::Int(*i),
        Value::Float(f) => DatabaseValue::Float(*f),
        Value::String(s) => DatabaseValue::String(s.clone()),
        Value::Bytes(b) => DatabaseValue::Bytes(b.clone()),
        Value::Json(j) => DatabaseValue::Json(j.clone()),
    }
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
/// write (using the driver's last-insert-id for `create`), so server-side
/// defaults and generated columns are reflected in the returned value.
#[async_trait]
pub trait Model: Send + Sync + Sized {
    fn table_name() -> &'static str;
    fn primary_key() -> &'static str {
        "id"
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

    async fn find(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<Self> {
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), id.into())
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

        if Self::timestamps() {
            let now = chrono::Utc::now().to_rfc3339();
            insert_data.push(("created_at".to_string(), Value::String(now.clone())));
            insert_data.push(("updated_at".to_string(), Value::String(now)));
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
                match result.last_insert_id {
                    Some(id) => Self::find(pool, id).await,
                    None => Self::from_json(data),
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
        let id = id.into();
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
            let now = chrono::Utc::now().to_rfc3339();
            update_data.push(("updated_at".to_string(), Value::String(now)));
        }

        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), id.clone())
            .update(update_data)
            .build_sql();

        match pool {
            ConnectionPool::Postgres(_) => {
                let row = fetch_one_row(pool, &sql, &params).await?;
                Self::from_json(row.to_json())
            }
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
            .where_eq(Self::primary_key(), id.into())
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
        let now = chrono::Utc::now().to_rfc3339();
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), id.into())
            .update(vec![(
                Self::deleted_at_column().to_string(),
                Value::String(now),
            )])
            .build_sql();
        execute_sql(pool, &sql, &params).await?;
        Ok(())
    }

    async fn restore(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let (sql, params) = Self::query()
            .for_database(pool.db_type())
            .where_eq(Self::primary_key(), id.into())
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
