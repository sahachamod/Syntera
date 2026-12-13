pub mod mongodb_driver;
pub mod mysql;
pub mod postgres;
pub mod redis_driver;
pub mod sqlite;

use async_trait::async_trait;
use serde_json::Value as JsonValue;

use crate::OrmResult;

#[derive(Debug, Clone)]
pub struct DatabaseRow {
    pub columns: Vec<String>,
    pub values: Vec<DatabaseValue>,
}

impl DatabaseRow {
    pub fn get(&self, column: &str) -> Option<&DatabaseValue> {
        self.columns
            .iter()
            .position(|c| c == column)
            .map(|i| &self.values[i])
    }

    pub fn get_string(&self, column: &str) -> Option<String> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::String(s) => Some(s.clone()),
            DatabaseValue::Int(i) => Some(i.to_string()),
            DatabaseValue::Float(f) => Some(f.to_string()),
            DatabaseValue::Uuid(u) => Some(u.to_string()),
            DatabaseValue::DateTime(dt) => Some(datetime_to_string(dt)),
            _ => None,
        })
    }

    pub fn get_uuid(&self, column: &str) -> Option<uuid::Uuid> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::Uuid(u) => Some(*u),
            DatabaseValue::String(s) => uuid::Uuid::parse_str(s).ok(),
            _ => None,
        })
    }

    pub fn get_datetime(&self, column: &str) -> Option<chrono::DateTime<chrono::Utc>> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::DateTime(dt) => Some(*dt),
            DatabaseValue::String(s) => parse_datetime(s),
            _ => None,
        })
    }

    pub fn get_i64(&self, column: &str) -> Option<i64> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::Int(i) => Some(*i),
            _ => None,
        })
    }

    pub fn get_f64(&self, column: &str) -> Option<f64> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::Float(f) => Some(*f),
            DatabaseValue::Int(i) => Some(*i as f64),
            _ => None,
        })
    }

    pub fn get_bool(&self, column: &str) -> Option<bool> {
        self.get(column).and_then(|v| match v {
            DatabaseValue::Bool(b) => Some(*b),
            _ => None,
        })
    }

    pub fn to_json(&self) -> JsonValue {
        let mut map = serde_json::Map::new();
        for (col, val) in self.columns.iter().zip(self.values.iter()) {
            map.insert(col.clone(), val.to_json());
        }
        JsonValue::Object(map)
    }
}

/// A value read from or bound to a database driver.
///
/// `Uuid` and `DateTime` bind as native `UUID` / `TIMESTAMPTZ` on Postgres and
/// as text on MySQL (`DateTime` binds natively there too) and SQLite. When
/// reading rows, `UUID` and timestamp columns decode into these variants, and
/// [`DatabaseValue::to_json`] renders them as the strings `serde` expects for
/// `uuid::Uuid` and `chrono::DateTime<Utc>` fields.
#[derive(Debug, Clone)]
pub enum DatabaseValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Bytes(Vec<u8>),
    Json(JsonValue),
    Uuid(uuid::Uuid),
    DateTime(chrono::DateTime<chrono::Utc>),
}

impl DatabaseValue {
    pub fn to_json(&self) -> JsonValue {
        match self {
            Self::Null => JsonValue::Null,
            Self::Bool(b) => JsonValue::Bool(*b),
            Self::Int(i) => JsonValue::Number((*i).into()),
            Self::Float(f) => serde_json::Number::from_f64(*f)
                .map(JsonValue::Number)
                .unwrap_or(JsonValue::Null),
            Self::String(s) => JsonValue::String(s.clone()),
            Self::Bytes(b) => JsonValue::String(base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                b,
            )),
            Self::Json(j) => j.clone(),
            Self::Uuid(u) => JsonValue::String(u.to_string()),
            Self::DateTime(dt) => JsonValue::String(datetime_to_string(dt)),
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
}

impl From<&crate::query::Value> for DatabaseValue {
    fn from(value: &crate::query::Value) -> Self {
        use crate::query::Value;
        match value {
            Value::Null => Self::Null,
            Value::Bool(b) => Self::Bool(*b),
            Value::Int(i) => Self::Int(*i),
            Value::Float(f) => Self::Float(*f),
            Value::String(s) => Self::String(s.clone()),
            Value::Bytes(b) => Self::Bytes(b.clone()),
            Value::Json(j) => Self::Json(j.clone()),
            Value::Uuid(u) => Self::Uuid(*u),
            Value::DateTime(dt) => Self::DateTime(*dt),
        }
    }
}

impl From<crate::query::Value> for DatabaseValue {
    fn from(value: crate::query::Value) -> Self {
        Self::from(&value)
    }
}

/// RFC 3339 with a `Z` suffix and only as many fractional digits as needed,
/// which `chrono`'s `serde` support parses back into `DateTime<Utc>`.
pub(crate) fn datetime_to_string(dt: &chrono::DateTime<chrono::Utc>) -> String {
    dt.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
}

/// Parses the timestamp formats the SQL backends produce: RFC 3339 (what the
/// ORM writes on SQLite) and `YYYY-MM-DD HH:MM:SS[.fff]` without an offset
/// (`CURRENT_TIMESTAMP` on SQLite), which is taken to be UTC.
pub(crate) fn parse_datetime(s: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&chrono::Utc));
    }
    for format in ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S%.f"] {
        if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(s, format) {
            return Some(naive.and_utc());
        }
    }
    None
}

#[derive(Debug)]
pub struct QueryResult {
    pub rows_affected: u64,
    /// The auto-generated primary key of the last inserted row, for drivers
    /// that support it (MySQL, SQLite). `None` for Postgres, which instead
    /// exposes inserted rows via `RETURNING *` on the query itself.
    pub last_insert_id: Option<i64>,
}

#[async_trait]
pub trait DatabaseDriver: Send + Sync {
    async fn execute(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<QueryResult>;
    async fn fetch_one(&self, query: &str, params: &[DatabaseValue]) -> OrmResult<DatabaseRow>;
    async fn fetch_all(&self, query: &str, params: &[DatabaseValue])
        -> OrmResult<Vec<DatabaseRow>>;
    async fn fetch_optional(
        &self,
        query: &str,
        params: &[DatabaseValue],
    ) -> OrmResult<Option<DatabaseRow>>;
}

#[async_trait]
pub trait TransactionHandle: Send + Sync {
    async fn begin(&mut self) -> OrmResult<()>;
    async fn commit(&mut self) -> OrmResult<()>;
    async fn rollback(&mut self) -> OrmResult<()>;
    async fn execute(&mut self, query: &str, params: &[DatabaseValue]) -> OrmResult<QueryResult>;
    async fn fetch_one(&mut self, query: &str, params: &[DatabaseValue]) -> OrmResult<DatabaseRow>;
    async fn fetch_all(
        &mut self,
        query: &str,
        params: &[DatabaseValue],
    ) -> OrmResult<Vec<DatabaseRow>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::Value;

    #[test]
    fn uuid_and_datetime_render_as_serde_compatible_json_strings() {
        let id = uuid::Uuid::new_v4();
        assert_eq!(
            DatabaseValue::Uuid(id).to_json(),
            JsonValue::String(id.to_string())
        );

        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-13T10:20:30.5Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let json = DatabaseValue::DateTime(dt).to_json();
        assert_eq!(json, JsonValue::String("2026-12-13T10:20:30.500Z".into()));
        let back: chrono::DateTime<chrono::Utc> = serde_json::from_value(json).unwrap();
        assert_eq!(back, dt);
    }

    #[test]
    fn parse_datetime_accepts_rfc3339_and_sqlite_current_timestamp() {
        let a = parse_datetime("2026-12-13T10:20:30+00:00").unwrap();
        let b = parse_datetime("2026-12-13 10:20:30").unwrap();
        assert_eq!(a, b);
        assert!(parse_datetime("not a date").is_none());
    }

    #[test]
    fn query_values_convert_to_driver_values() {
        let id = uuid::Uuid::new_v4();
        assert!(matches!(DatabaseValue::from(Value::Uuid(id)), DatabaseValue::Uuid(u) if u == id));
        assert!(matches!(
            DatabaseValue::from(&Value::Null),
            DatabaseValue::Null
        ));
        assert!(matches!(
            DatabaseValue::from(Value::from("x")),
            DatabaseValue::String(s) if s == "x"
        ));
    }

    #[test]
    fn row_getters_read_typed_and_string_forms() {
        let id = uuid::Uuid::new_v4();
        let row = DatabaseRow {
            columns: vec!["id".into(), "legacy_id".into(), "at".into()],
            values: vec![
                DatabaseValue::Uuid(id),
                DatabaseValue::String(id.to_string()),
                DatabaseValue::String("2026-12-13 10:20:30".into()),
            ],
        };
        assert_eq!(row.get_uuid("id"), Some(id));
        assert_eq!(row.get_uuid("legacy_id"), Some(id));
        assert_eq!(row.get_string("id"), Some(id.to_string()));
        assert!(row.get_datetime("at").is_some());
    }
}
