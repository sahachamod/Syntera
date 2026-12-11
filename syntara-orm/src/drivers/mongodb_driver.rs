use async_trait::async_trait;
use mongodb::bson::{doc, Bson, Document};
use mongodb::options::FindOptions;
use mongodb::Client;
use serde_json::Value as JsonValue;
use tokio_stream::StreamExt;

use crate::{OrmError, OrmResult};

pub struct MongoDriver {
    client: Client,
    database: String,
}

impl MongoDriver {
    pub fn new(client: Client, database: &str) -> Self {
        Self {
            client,
            database: database.to_string(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn db(&self) -> mongodb::Database {
        self.client.database(&self.database)
    }

    pub fn collection(&self, name: &str) -> mongodb::Collection<Document> {
        self.db().collection(name)
    }

    pub async fn find_one(
        &self,
        collection: &str,
        filter: Document,
    ) -> OrmResult<Option<Document>> {
        self.collection(collection)
            .find_one(filter)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn find_many(
        &self,
        collection: &str,
        filter: Document,
        limit: Option<i64>,
        skip: Option<u64>,
        sort: Option<Document>,
    ) -> OrmResult<Vec<Document>> {
        use tokio_stream::StreamExt;

        let mut options = FindOptions::default();
        options.limit = limit;
        options.skip = skip;
        options.sort = sort;

        let mut cursor = self
            .collection(collection)
            .find(filter)
            .with_options(options)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;

        let mut results = Vec::new();
        while let Some(doc) = cursor.next().await {
            results.push(doc.map_err(|e| OrmError::QueryFailed(e.to_string()))?);
        }
        Ok(results)
    }

    pub async fn insert_one(
        &self,
        collection: &str,
        document: Document,
    ) -> OrmResult<String> {
        let result = self
            .collection(collection)
            .insert_one(document)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;

        match result.inserted_id {
            Bson::ObjectId(id) => Ok(id.to_hex()),
            other => Ok(other.to_string()),
        }
    }

    pub async fn insert_many(
        &self,
        collection: &str,
        documents: Vec<Document>,
    ) -> OrmResult<Vec<String>> {
        let result = self
            .collection(collection)
            .insert_many(documents)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;

        Ok(result
            .inserted_ids
            .values()
            .map(|id| match id {
                Bson::ObjectId(oid) => oid.to_hex(),
                other => other.to_string(),
            })
            .collect())
    }

    pub async fn update_one(
        &self,
        collection: &str,
        filter: Document,
        update: Document,
    ) -> OrmResult<u64> {
        let result = self
            .collection(collection)
            .update_one(filter, doc! { "$set": update })
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(result.modified_count)
    }

    pub async fn update_many(
        &self,
        collection: &str,
        filter: Document,
        update: Document,
    ) -> OrmResult<u64> {
        let result = self
            .collection(collection)
            .update_many(filter, doc! { "$set": update })
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(result.modified_count)
    }

    pub async fn delete_one(&self, collection: &str, filter: Document) -> OrmResult<u64> {
        let result = self
            .collection(collection)
            .delete_one(filter)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(result.deleted_count)
    }

    pub async fn delete_many(&self, collection: &str, filter: Document) -> OrmResult<u64> {
        let result = self
            .collection(collection)
            .delete_many(filter)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(result.deleted_count)
    }

    pub async fn count(
        &self,
        collection: &str,
        filter: Option<Document>,
    ) -> OrmResult<u64> {
        self.collection(collection)
            .count_documents(filter.unwrap_or_default())
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn aggregate(
        &self,
        collection: &str,
        pipeline: Vec<Document>,
    ) -> OrmResult<Vec<Document>> {
        use tokio_stream::StreamExt;

        let mut cursor = self
            .collection(collection)
            .aggregate(pipeline)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;

        let mut results = Vec::new();
        while let Some(doc) = cursor.next().await {
            results.push(doc.map_err(|e| OrmError::QueryFailed(e.to_string()))?);
        }
        Ok(results)
    }

    pub async fn create_index(
        &self,
        collection: &str,
        keys: Document,
        unique: bool,
    ) -> OrmResult<String> {
        use mongodb::options::IndexOptions;

        let mut options = IndexOptions::default();
        options.unique = Some(unique);

        let model = mongodb::IndexModel::builder()
            .keys(keys)
            .options(options)
            .build();

        self.collection(collection)
            .create_index(model)
            .await
            .map(|r| r.index_name)
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn drop_collection(&self, collection: &str) -> OrmResult<()> {
        self.collection(collection)
            .drop()
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn list_collections(&self) -> OrmResult<Vec<String>> {
        self.db()
            .list_collection_names()
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }
}

pub fn json_to_bson(value: &JsonValue) -> Bson {
    match value {
        JsonValue::Null => Bson::Null,
        JsonValue::Bool(b) => Bson::Boolean(*b),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Bson::Int64(i)
            } else if let Some(f) = n.as_f64() {
                Bson::Double(f)
            } else {
                Bson::String(n.to_string())
            }
        }
        JsonValue::String(s) => Bson::String(s.clone()),
        JsonValue::Array(arr) => {
            Bson::Array(arr.iter().map(json_to_bson).collect())
        }
        JsonValue::Object(obj) => {
            let mut doc = Document::new();
            for (k, v) in obj {
                doc.insert(k.clone(), json_to_bson(v));
            }
            Bson::Document(doc)
        }
    }
}

pub fn json_to_document(value: &JsonValue) -> OrmResult<Document> {
    match json_to_bson(value) {
        Bson::Document(doc) => Ok(doc),
        _ => Err(OrmError::SerializationError(
            "Expected JSON object for BSON document conversion".into(),
        )),
    }
}
