//! Define a `Model`, create a table, and run real CRUD against in-memory SQLite.
//!
//! Run with: `cargo run -p syntara-orm --example sqlite_crud`

use serde_json::{json, Value as JsonValue};
use syntara_orm::connection::connect;
use syntara_orm::{DatabaseConfig, Model, OrmResult, Schema};

#[derive(Debug)]
struct User {
    id: Option<i64>,
    name: String,
    email: String,
}

impl Model for User {
    fn table_name() -> &'static str {
        "users"
    }

    fn fillable() -> &'static [&'static str] {
        &["name", "email"]
    }

    fn from_json(data: JsonValue) -> OrmResult<Self> {
        Ok(Self {
            id: data.get("id").and_then(JsonValue::as_i64),
            name: data
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_string(),
            email: data
                .get("email")
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_string(),
        })
    }

    fn to_json(&self) -> OrmResult<JsonValue> {
        Ok(json!({ "id": self.id, "name": self.name, "email": self.email }))
    }
}

#[tokio::main]
async fn main() -> OrmResult<()> {
    let config = DatabaseConfig::new("sqlite::memory:")?;
    let pool = connect(&config).await?;

    let mut schema = Schema::new(pool.clone());
    schema.create_table("users", |table| {
        table.id();
        table.string("name", 255);
        table.string("email", 255);
        table.timestamps();
    });
    schema.execute().await?;

    let ada = User::create(
        &pool,
        json!({ "name": "Ada Lovelace", "email": "ada@example.com" }),
    )
    .await?;
    println!("created: {ada:?}");

    let found = User::find(&pool, ada.id.unwrap()).await?;
    println!("found:   {found:?}");

    let updated = User::update_record(
        &pool,
        ada.id.unwrap(),
        json!({ "name": "Ada, Countess of Lovelace" }),
    )
    .await?;
    println!("updated: {updated:?}");

    println!("count:   {}", User::count(&pool).await?);

    User::delete_record(&pool, ada.id.unwrap()).await?;
    println!("deleted. count now: {}", User::count(&pool).await?);

    Ok(())
}
