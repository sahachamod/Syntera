//! Tests for `#[derive(Model)]` and `#[model(...)]`: the generated trait
//! methods, and a full CRUD round trip on SQLite with a derived UUID model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use syntara_orm::connection::connect;
use syntara_orm::prelude::*;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
#[syntara(table = "articles")]
pub struct Article {
    #[syntara(primary_key)]
    pub id: Uuid,
    pub title: String,
    pub body: String,
    #[syntara(hidden)]
    pub internal_note: Option<String>,
    #[syntara(guarded)]
    pub views: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[syntara(fillable = "name", hidden = "secret", timestamps = false)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[syntara(primary_key = "code")]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[test]
fn derive_infers_table_key_columns_and_soft_deletes() {
    assert_eq!(Article::table_name(), "articles");
    assert_eq!(Article::primary_key(), "id");
    assert!(Article::uuid_primary_key());
    // Not the key, timestamps, or `#[syntara(guarded)]` fields.
    assert_eq!(Article::fillable(), ["title", "body", "internal_note"]);
    assert_eq!(Article::hidden(), ["internal_note"]);
    assert!(Article::timestamps());
    // `deleted_at` present => SoftDelete is implemented.
    assert_eq!(<Article as SoftDelete>::deleted_at_column(), "deleted_at");
}

#[test]
fn derive_respects_explicit_options_and_defaults_the_table_name() {
    assert_eq!(Category::table_name(), "categories");
    assert!(!Category::uuid_primary_key());
    assert_eq!(Category::fillable(), ["name"]);
    assert_eq!(Category::hidden(), ["secret"]);
    assert!(!Category::timestamps());

    // No created_at/updated_at fields => no timestamps by default.
    assert_eq!(Country::table_name(), "countries");
    assert_eq!(Country::primary_key(), "code");
    assert!(!Country::timestamps());
    assert_eq!(Country::fillable(), ["name"]);
}

#[test]
fn derived_json_conversion_and_hidden_filtering() {
    let category = Category {
        id: 1,
        name: "Books".into(),
        secret: "s3cr3t".into(),
    };
    let json = category.to_json().unwrap();
    assert_eq!(json["name"], "Books");
    let filtered = category.to_filtered_json().unwrap();
    assert!(filtered.get("secret").is_none());
    let back = Category::from_json(json).unwrap();
    assert_eq!(back.name, "Books");
}

// `#[model]` adds the derives the struct is missing and strips the field
// markers it reads.
#[model(table = "people")]
pub struct Person {
    #[syntara(primary_key)]
    pub id: i64,
    pub name: String,
}

// `#[model]` must come before `#[derive]`: an attribute macro only sees the
// attributes that follow it.
#[model]
#[derive(Serialize, Deserialize)]
pub struct Tag {
    pub id: i64,
    pub label: String,
}

#[test]
fn model_attribute_implements_model_and_adds_missing_derives() {
    assert_eq!(Person::table_name(), "people");
    assert_eq!(Person::fillable(), ["name"]);
    let person = Person {
        id: 1,
        name: "Ada".into(),
    };
    // Debug, Clone and Serialize were added by the attribute.
    let cloned = person.clone();
    assert_eq!(format!("{cloned:?}"), "Person { id: 1, name: \"Ada\" }");
    assert_eq!(person.to_json().unwrap(), json!({"id": 1, "name": "Ada"}));

    // Serialize/Deserialize were already derived; no conflicting impls.
    assert_eq!(Tag::table_name(), "tags");
    let tag = Tag::from_json(json!({"id": 2, "label": "rust"})).unwrap();
    assert_eq!(tag.clone().label, "rust");
}

async fn sqlite_pool() -> ConnectionPool {
    let pool = connect(&DatabaseConfig::new("sqlite::memory:").unwrap())
        .await
        .unwrap();
    let mut schema = Schema::new(pool.clone());
    schema.create_table("articles", |table| {
        table.uuid_id();
        table.string("title", 255);
        table.text("body");
        table.text("internal_note").nullable();
        table.big_integer("views").default("0");
        table.timestamps();
        table.soft_deletes();
    });
    schema.execute().await.unwrap();
    pool
}

#[tokio::test]
async fn derived_uuid_model_crud_on_sqlite() {
    let pool = sqlite_pool().await;

    // The UUID key is generated (SQLite has no default for it) and the row is
    // re-read by that key.
    let article = Article::create(&pool, json!({"title": "Hi", "body": "First", "views": 99}))
        .await
        .unwrap();
    assert_eq!(article.title, "Hi");
    assert_eq!(article.views, 0, "guarded field must not be mass-assigned");
    assert!(article.deleted_at.is_none());

    let found = Article::find(&pool, article.id).await.unwrap();
    assert_eq!(found, article);
    let by_string = Article::find(&pool, article.id.to_string()).await.unwrap();
    assert_eq!(by_string.id, article.id);

    let updated = Article::update_record(&pool, article.id, json!({"title": "Hello"}))
        .await
        .unwrap();
    assert_eq!(updated.title, "Hello");

    Article::soft_delete(&pool, article.id).await.unwrap();
    assert!(Article::find(&pool, article.id)
        .await
        .unwrap()
        .deleted_at
        .is_some());
    Article::restore(&pool, article.id).await.unwrap();
    assert!(Article::find(&pool, article.id)
        .await
        .unwrap()
        .deleted_at
        .is_none());

    Article::delete_record(&pool, article.id).await.unwrap();
    assert!(matches!(
        Article::find(&pool, article.id).await,
        Err(OrmError::NotFound)
    ));
}
