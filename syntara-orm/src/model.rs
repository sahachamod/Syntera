use async_trait::async_trait;
use serde_json::Value as JsonValue;

use crate::connection::ConnectionPool;
use crate::query::{QueryBuilder, Value};
use crate::{OrmError, OrmResult};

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

    async fn find(_pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<Self> {
        let _ = Self::query()
            .where_eq(Self::primary_key(), id.into())
            .limit(1)
            .build_sql();

        Err(OrmError::NotFound)
    }

    async fn find_or_fail(pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<Self> {
        Self::find(pool, id).await
    }

    async fn all(_pool: &ConnectionPool) -> OrmResult<Vec<Self>> {
        let _ = Self::query().build_sql();
        Ok(Vec::new())
    }

    async fn create(_pool: &ConnectionPool, data: JsonValue) -> OrmResult<Self> {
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

        let _ = Self::query().insert(insert_data).build_sql();

        Self::from_json(data)
    }

    async fn update_record(
        _pool: &ConnectionPool,
        id: impl Into<Value> + Send,
        data: JsonValue,
    ) -> OrmResult<Self> {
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

        let _ = Self::query()
            .where_eq(Self::primary_key(), id.into())
            .update(update_data)
            .build_sql();

        Self::from_json(data)
    }

    async fn delete_record(_pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let _ = Self::query()
            .where_eq(Self::primary_key(), id.into())
            .delete()
            .build_sql();
        Ok(())
    }

    async fn count(_pool: &ConnectionPool) -> OrmResult<u64> {
        let _ = Self::query().build_count_sql();
        Ok(0)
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

    async fn soft_delete(_pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let _ = Self::query()
            .where_eq(Self::primary_key(), id.into())
            .update(vec![(
                Self::deleted_at_column().to_string(),
                Value::String(now),
            )])
            .build_sql();
        Ok(())
    }

    async fn restore(_pool: &ConnectionPool, id: impl Into<Value> + Send) -> OrmResult<()> {
        let _ = Self::query()
            .where_eq(Self::primary_key(), id.into())
            .update(vec![(Self::deleted_at_column().to_string(), Value::Null)])
            .build_sql();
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
