//! Each macro exercised against real syntara-core/syntara-orm types, not
//! just checked for "compiles" — a wrong trait name or signature (the bug
//! this file exists to catch) only shows up when something downstream
//! actually calls the generated code.

use serde::{Deserialize, Serialize};
use syntara_macros::{controller, guard, model};

// ---------------------------------------------------------------------
// #[model]: Model + SoftDelete, exercised with a real in-memory sqlite db.
// ---------------------------------------------------------------------

#[model(soft_deletes = true)]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Post {
    id: Option<i64>,
    title: String,
    created_at: Option<String>,
    updated_at: Option<String>,
    deleted_at: Option<String>,
}

#[tokio::test]
async fn model_macro_generates_working_crud_and_soft_delete() {
    use syntara_orm::connection::{connect, DatabaseConfig};
    use syntara_orm::schema::Schema;
    use syntara_orm::{Model, SoftDelete};

    assert_eq!(Post::table_name(), "posts");
    assert_eq!(Post::primary_key(), "id");
    assert_eq!(Post::fillable(), &["title"]);

    let config = DatabaseConfig::new("sqlite::memory:").expect("valid test db url");
    let pool = connect(&config).await.expect("connect to in-memory sqlite");

    let mut schema = Schema::new(pool.clone());
    schema.create_table("posts", |table| {
        table.id();
        table.string("title", 255);
        table.timestamps();
        table.string("deleted_at", 255).nullable();
    });
    schema.execute().await.expect("create test schema");

    let created = Post::create(&pool, serde_json::json!({ "title": "Hello" }))
        .await
        .expect("create");
    assert_eq!(created.title, "Hello");

    let found = Post::find(&pool, created.id.unwrap()).await.expect("find");
    assert_eq!(found.title, "Hello");

    Post::soft_delete(&pool, created.id.unwrap())
        .await
        .expect("soft delete");
}

// A `Uuid` primary key is detected: `create` generates the key, and lookups
// accept it as a `Uuid` or as its string form.
#[model]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Note {
    id: uuid::Uuid,
    body: String,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[tokio::test]
async fn model_macro_detects_a_uuid_primary_key() {
    use syntara_orm::connection::{connect, DatabaseConfig};
    use syntara_orm::schema::Schema;
    use syntara_orm::Model;

    assert!(Note::uuid_primary_key());
    assert!(!Post::uuid_primary_key());

    let config = DatabaseConfig::new("sqlite::memory:").expect("valid test db url");
    let pool = connect(&config).await.expect("connect to in-memory sqlite");

    let mut schema = Schema::new(pool.clone());
    schema.create_table("notes", |table| {
        table.uuid_id();
        table.text("body");
        table.timestamps();
    });
    schema.execute().await.expect("create test schema");

    // SQLite has no default for a UUID column, so `create` has to generate it.
    let created = Note::create(&pool, serde_json::json!({ "body": "hi" }))
        .await
        .expect("create");
    assert_eq!(created.body, "hi");

    let found = Note::find(&pool, created.id).await.expect("find by Uuid");
    assert_eq!(found, created);
    let by_string = Note::find(&pool, created.id.to_string())
        .await
        .expect("find by string");
    assert_eq!(by_string.id, created.id);

    Note::delete_record(&pool, created.id)
        .await
        .expect("delete");
    assert!(Note::find(&pool, created.id).await.is_err());
}

// ---------------------------------------------------------------------
// derive(Event): must implement the real syntara_core::events::Event.
// ---------------------------------------------------------------------

#[derive(Serialize, syntara_macros::Event)]
struct PostCreated {
    post_id: i64,
}

#[test]
fn event_derive_implements_the_real_event_trait() {
    use syntara_core::events::Event;

    let event = PostCreated { post_id: 42 };
    assert_eq!(event.name(), "post_created");
    assert_eq!(event.payload(), serde_json::json!({ "post_id": 42 }));
}

// ---------------------------------------------------------------------
// #[guard]: generates a real axum middleware function using RoleGuard.
// ---------------------------------------------------------------------

#[guard(role = "admin")]
async fn admin_only() {}

#[tokio::test]
async fn guard_macro_allows_matching_role_and_rejects_others() {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::get;
    use axum::Router;
    use http_body_util::BodyExt;
    use syntara_core::auth::AuthUser;
    use tower::ServiceExt;

    async fn handler() -> &'static str {
        "ok"
    }

    let app = Router::new()
        .route("/admin", get(handler))
        .route_layer(axum::middleware::from_fn(admin_only));

    let admin_user = AuthUser {
        id: uuid::Uuid::new_v4(),
        email: "admin@example.com".into(),
        roles: ["admin".to_string()].into_iter().collect(),
        permissions: Default::default(),
    };
    let mut admin_request = Request::builder()
        .uri("/admin")
        .body(Body::empty())
        .unwrap();
    admin_request.extensions_mut().insert(admin_user);

    let response = app.clone().oneshot(admin_request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"ok");

    let guest_user = AuthUser {
        id: uuid::Uuid::new_v4(),
        email: "guest@example.com".into(),
        roles: ["guest".to_string()].into_iter().collect(),
        permissions: Default::default(),
    };
    let mut guest_request = Request::builder()
        .uri("/admin")
        .body(Body::empty())
        .unwrap();
    guest_request.extensions_mut().insert(guest_user);

    let response = app.oneshot(guest_request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

// ---------------------------------------------------------------------
// #[controller]: a self-contained helper, no downstream real type to check
// against beyond its own output.
// ---------------------------------------------------------------------

#[controller(path = "/widgets")]
struct WidgetController;

#[test]
fn controller_macro_exposes_the_given_route_prefix() {
    assert_eq!(WidgetController::route_prefix(), "/widgets");
}

// ---------------------------------------------------------------------
// derive(Dto): plain, self-contained from_json/to_json round trip.
// ---------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize, syntara_macros::Dto)]
struct CreatePostDto {
    title: String,
}

#[test]
fn dto_derive_round_trips_through_json() {
    let dto = CreatePostDto {
        title: "Hello".into(),
    };
    let json = dto.to_json();
    let back = CreatePostDto::from_json(json).unwrap();
    assert_eq!(back.title, "Hello");
}
