//! Minimal Syntara HTTP server.
//!
//! Run with: `cargo run -p syntara-core --example hello_server`
//! Then in another terminal: `curl http://127.0.0.1:3000/hello`

use syntara_core::prelude::*;

async fn hello() -> &'static str {
    "Hello from Syntara!"
}

async fn echo(axum::extract::Path(name): axum::extract::Path<String>) -> Json<JsonValue> {
    Json(json!({ "message": format!("Hello, {name}!") }))
}

#[tokio::main]
async fn main() -> syntara_core::Result<()> {
    let router = SyntaraRouter::new()
        .get("/hello", hello)
        .get("/hello/:name", echo);

    Syntara::create()
        .with_config_file(std::env::current_dir().unwrap_or_default())?
        // This example doesn't use a database. "none" isn't one of the
        // drivers syntara-orm implements, so no connection is attempted —
        // see DatabaseConfig::connection_url.
        .with_database(DatabaseConfig {
            driver: "none".into(),
            ..Default::default()
        })
        .register_routes(router)
        .serve()
        .await
}
