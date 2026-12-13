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

#[derive(Debug, Clone)]
pub enum DatabaseValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Bytes(Vec<u8>),
    Json(JsonValue),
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
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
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
