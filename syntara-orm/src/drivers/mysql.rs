use async_trait::async_trait;
use sqlx::{Column, MySqlPool, Row, TypeInfo, ValueRef};

use super::{DatabaseDriver, DatabaseRow, DatabaseValue, QueryResult};
use crate::{OrmError, OrmResult};

pub struct MySqlDriver {
    pool: MySqlPool,
}

impl MySqlDriver {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &MySqlPool {
        &self.pool
    }
}

fn bind_params<'q>(
    mut query: sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments>,
    params: &'q [DatabaseValue],
) -> sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments> {
    for param in params {
        query = match param {
            DatabaseValue::Null => query.bind(None::<String>),
            DatabaseValue::Bool(b) => query.bind(b),
            DatabaseValue::Int(i) => query.bind(i),
            DatabaseValue::Float(f) => query.bind(f),
            DatabaseValue::String(s) => query.bind(s.as_str()),
            DatabaseValue::Bytes(b) => query.bind(b.as_slice()),
            DatabaseValue::Json(j) => query.bind(j.to_string()),
            // `Schema::uuid`/`uuid_id` create CHAR(36) columns on MySQL, so
            // bind the hyphenated text form (sqlx would otherwise send 16 bytes).
            DatabaseValue::Uuid(u) => query.bind(u.to_string()),
            DatabaseValue::DateTime(dt) => query.bind(*dt),
        };
    }
    query
}

fn mysql_row_to_db_row(row: &sqlx::mysql::MySqlRow) -> DatabaseRow {
    let columns: Vec<String> = row.columns().iter().map(|c| c.name().to_string()).collect();
    let mut values = Vec::with_capacity(columns.len());

    for col in row.columns() {
        let ordinal = col.ordinal();
        let is_null = row
            .try_get_raw(ordinal)
            .map(|raw| raw.is_null())
            .unwrap_or(false);

        let val = if is_null {
            DatabaseValue::Null
        } else {
            let type_name = col.type_info().name();
            match type_name {
                "BOOLEAN" | "TINYINT(1)" => row
                    .try_get::<bool, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Bool),
                "TINYINT" | "SMALLINT" | "MEDIUMINT" | "INT" => row
                    .try_get::<i32, _>(ordinal)
                    .ok()
                    .map(|i| DatabaseValue::Int(i as i64)),
                "BIGINT" => row.try_get::<i64, _>(ordinal).ok().map(DatabaseValue::Int),
                "FLOAT" => row
                    .try_get::<f32, _>(ordinal)
                    .ok()
                    .map(|f| DatabaseValue::Float(f as f64)),
                "DOUBLE" | "DECIMAL" => row
                    .try_get::<f64, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Float),
                "BLOB" | "TINYBLOB" | "MEDIUMBLOB" | "LONGBLOB" | "BINARY" | "VARBINARY" => row
                    .try_get::<Vec<u8>, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Bytes),
                "JSON" => row
                    .try_get::<String, _>(ordinal)
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .map(DatabaseValue::Json),
                "VARCHAR" | "CHAR" | "TEXT" | "TINYTEXT" | "MEDIUMTEXT" | "LONGTEXT" => row
                    .try_get::<String, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::String),
                "TIMESTAMP" | "DATETIME" => row
                    .try_get::<chrono::DateTime<chrono::Utc>, _>(ordinal)
                    .ok()
                    .or_else(|| {
                        row.try_get::<chrono::NaiveDateTime, _>(ordinal)
                            .ok()
                            .map(|dt| dt.and_utc())
                    })
                    .map(DatabaseValue::DateTime),
                "DATE" => row
                    .try_get::<chrono::NaiveDate, _>(ordinal)
                    .ok()
                    .map(|d| DatabaseValue::String(d.to_string())),
                "TIME" => row
                    .try_get::<chrono::NaiveTime, _>(ordinal)
                    .ok()
                    .map(|t| DatabaseValue::String(t.to_string())),
                // Computed/expression columns may report an unexpected or generic
                // type name — probe in order instead of assuming text.
                _ => row
                    .try_get::<i64, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Int)
                    .or_else(|| {
                        row.try_get::<f64, _>(ordinal)
                            .ok()
                            .map(DatabaseValue::Float)
                    })
                    .or_else(|| {
                        row.try_get::<bool, _>(ordinal)
                            .ok()
                            .map(DatabaseValue::Bool)
                    })
                    .or_else(|| {
                        row.try_get::<String, _>(ordinal)
                            .ok()
                            .map(DatabaseValue::String)
                    })
                    .or_else(|| {
                        row.try_get::<Vec<u8>, _>(ordinal)
                            .ok()
                            .map(DatabaseValue::Bytes)
                    }),
            }
            .unwrap_or(DatabaseValue::Null)
        };
        values.push(val);
    }

    DatabaseRow { columns, values }
}

#[async_trait]
impl DatabaseDriver for MySqlDriver {
    async fn execute(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<QueryResult> {
        let q = bind_params(sqlx::query(query), params);
        let result = q
            .execute(&self.pool)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(QueryResult {
            rows_affected: result.rows_affected(),
            last_insert_id: Some(result.last_insert_id() as i64),
        })
    }

    async fn fetch_one(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<DatabaseRow> {
        let q = bind_params(sqlx::query(query), params);
        let row = q.fetch_one(&self.pool).await.map_err(|e| match e {
            sqlx::Error::RowNotFound => OrmError::NotFound,
            other => OrmError::QueryFailed(other.to_string()),
        })?;
        Ok(mysql_row_to_db_row(&row))
    }

    async fn fetch_all(
        &self,
        query: &str,
        params: &[DatabaseValue],
    ) -> OrmResult<Vec<DatabaseRow>> {
        let q = bind_params(sqlx::query(query), params);
        let rows = q
            .fetch_all(&self.pool)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(rows.iter().map(mysql_row_to_db_row).collect())
    }

    async fn fetch_optional(
        &self,
        query: &str,
        params: &[DatabaseValue],
    ) -> OrmResult<Option<DatabaseRow>> {
        let q = bind_params(sqlx::query(query), params);
        let row = q
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(row.as_ref().map(mysql_row_to_db_row))
    }
}
