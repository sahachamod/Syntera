use async_trait::async_trait;
use sqlx::{Column, MySqlPool, Row, TypeInfo};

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
        };
    }
    query
}

fn mysql_row_to_db_row(row: &sqlx::mysql::MySqlRow) -> DatabaseRow {
    let columns: Vec<String> = row.columns().iter().map(|c| c.name().to_string()).collect();
    let mut values = Vec::with_capacity(columns.len());

    for col in row.columns() {
        let type_name = col.type_info().name();
        let val = match type_name {
            "BOOLEAN" | "TINYINT(1)" => row
                .try_get::<bool, _>(col.ordinal())
                .ok()
                .map(DatabaseValue::Bool)
                .unwrap_or(DatabaseValue::Null),
            "TINYINT" | "SMALLINT" | "MEDIUMINT" | "INT" => row
                .try_get::<i32, _>(col.ordinal())
                .ok()
                .map(|i| DatabaseValue::Int(i as i64))
                .unwrap_or(DatabaseValue::Null),
            "BIGINT" => row
                .try_get::<i64, _>(col.ordinal())
                .ok()
                .map(DatabaseValue::Int)
                .unwrap_or(DatabaseValue::Null),
            "FLOAT" => row
                .try_get::<f32, _>(col.ordinal())
                .ok()
                .map(|f| DatabaseValue::Float(f as f64))
                .unwrap_or(DatabaseValue::Null),
            "DOUBLE" | "DECIMAL" => row
                .try_get::<f64, _>(col.ordinal())
                .ok()
                .map(DatabaseValue::Float)
                .unwrap_or(DatabaseValue::Null),
            "BLOB" | "TINYBLOB" | "MEDIUMBLOB" | "LONGBLOB" | "BINARY" | "VARBINARY" => row
                .try_get::<Vec<u8>, _>(col.ordinal())
                .ok()
                .map(DatabaseValue::Bytes)
                .unwrap_or(DatabaseValue::Null),
            "JSON" => row
                .try_get::<String, _>(col.ordinal())
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .map(DatabaseValue::Json)
                .unwrap_or(DatabaseValue::Null),
            _ => row
                .try_get::<String, _>(col.ordinal())
                .ok()
                .map(DatabaseValue::String)
                .unwrap_or(DatabaseValue::Null),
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
        })
    }

    async fn fetch_one(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<DatabaseRow> {
        let q = bind_params(sqlx::query(query), params);
        let row = q
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => OrmError::NotFound,
                other => OrmError::QueryFailed(other.to_string()),
            })?;
        Ok(mysql_row_to_db_row(&row))
    }

    async fn fetch_all(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<Vec<DatabaseRow>> {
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
