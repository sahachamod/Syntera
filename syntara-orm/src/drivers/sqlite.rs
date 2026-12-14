use async_trait::async_trait;
use sqlx::{Column, Row, SqlitePool, TypeInfo, ValueRef};

use super::{DatabaseDriver, DatabaseRow, DatabaseValue, QueryResult};
use crate::{OrmError, OrmResult};

pub struct SqliteDriver {
    pool: SqlitePool,
}

impl SqliteDriver {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

fn bind_params<'q>(
    mut query: sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments<'q>>,
    params: &'q [DatabaseValue],
) -> sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments<'q>> {
    for param in params {
        query = match param {
            DatabaseValue::Null => query.bind(None::<String>),
            DatabaseValue::Bool(b) => query.bind(b),
            DatabaseValue::Int(i) => query.bind(i),
            DatabaseValue::Float(f) => query.bind(f),
            DatabaseValue::String(s) => query.bind(s.as_str()),
            DatabaseValue::Bytes(b) => query.bind(b.as_slice()),
            DatabaseValue::Json(j) => query.bind(j.to_string()),
            // SQLite has no UUID/timestamp types; `Schema` declares these
            // columns as TEXT, so store the text forms.
            DatabaseValue::Uuid(u) => query.bind(u.to_string()),
            DatabaseValue::DateTime(dt) => query.bind(dt.to_rfc3339()),
        };
    }
    query
}

fn sqlite_row_to_db_row(row: &sqlx::sqlite::SqliteRow) -> DatabaseRow {
    let columns: Vec<String> = row.columns().iter().map(|c| c.name().to_string()).collect();
    let mut values = Vec::with_capacity(columns.len());

    for col in row.columns() {
        let ordinal = col.ordinal();

        // SQLite is dynamically typed per-value, and `try_get::<String, _>` on a
        // NULL column does not error here — it decodes as `""`. Checking the raw
        // value's nullness first avoids misreading NULL as an empty string.
        let is_null = row
            .try_get_raw(ordinal)
            .map(|raw| raw.is_null())
            .unwrap_or(false);

        let val = if is_null {
            DatabaseValue::Null
        } else {
            let type_name = col.type_info().name();
            match type_name {
                "BOOLEAN" => row
                    .try_get::<bool, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Bool),
                "INTEGER" => row.try_get::<i64, _>(ordinal).ok().map(DatabaseValue::Int),
                "REAL" => row
                    .try_get::<f64, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Float),
                "BLOB" => row
                    .try_get::<Vec<u8>, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::Bytes),
                "TEXT" => row
                    .try_get::<String, _>(ordinal)
                    .ok()
                    .map(DatabaseValue::String),
                // Columns declared TIMESTAMP/DATETIME hold text; normalize both
                // what the ORM writes (RFC 3339) and `CURRENT_TIMESTAMP`
                // (`YYYY-MM-DD HH:MM:SS`, UTC) so they deserialize into
                // `DateTime<Utc>`. Unparseable text is kept as-is.
                "DATETIME" => row.try_get::<String, _>(ordinal).ok().map(|s| {
                    super::parse_datetime(&s)
                        .map(DatabaseValue::DateTime)
                        .unwrap_or(DatabaseValue::String(s))
                }),
                // Expressions (e.g. `COUNT(*)`) report no declared type ("NULL"),
                // and other declared types aren't in the list above — probe in
                // order instead of assuming a type.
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
impl DatabaseDriver for SqliteDriver {
    async fn execute(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<QueryResult> {
        let q = bind_params(sqlx::query(query), params);
        let result = q
            .execute(&self.pool)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(QueryResult {
            rows_affected: result.rows_affected(),
            last_insert_id: Some(result.last_insert_rowid()),
        })
    }

    async fn fetch_one(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<DatabaseRow> {
        let q = bind_params(sqlx::query(query), params);
        let row = q.fetch_one(&self.pool).await.map_err(|e| match e {
            sqlx::Error::RowNotFound => OrmError::NotFound,
            other => OrmError::QueryFailed(other.to_string()),
        })?;
        Ok(sqlite_row_to_db_row(&row))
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
        Ok(rows.iter().map(sqlite_row_to_db_row).collect())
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
        Ok(row.as_ref().map(sqlite_row_to_db_row))
    }
}
