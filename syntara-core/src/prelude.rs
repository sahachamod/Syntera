//! The single import most Syntara applications need:
//! `use syntara_core::prelude::*;`
//!
//! Re-exports the application bootstrap types, configuration structs, error type,
//! router, the ORM's `Model`/`SoftDelete` traits and connection type, and the
//! `axum`/`serde_json` pieces used in nearly every handler, so route, controller
//! and model modules rarely need their own extra `use` statements — including no
//! direct `syntara-orm` dependency, since it's all reachable through here.

pub use crate::app::{AppConfig, AppState, SyntaraApp};
pub use crate::config::{
    AuthConfig, Config, CorsConfig, CryptoConfig, DatabaseConfig, MailConfig, ServerConfig,
};
pub use crate::controller::{
    bad_request, created, forbidden, internal_error, no_content, not_found, ok, unauthorized,
    ApiResponse, Controller, JsonResponse, ResponseBuilder,
};
pub use crate::error::SyntaraError;
pub use crate::http::response::{PaginatedResponse, PaginationInfo, SyntaraResponse};
pub use crate::router::SyntaraRouter;
pub use crate::validation::{validate, RuleValidator, ValidationErrors};
pub use crate::Syntara;

pub use crate::events::{Event, EventDispatcher, EventListener, SimpleEvent};
pub use crate::jobs::{Job, JobQueue};
pub use crate::mail::{BuiltMail, MailBuilder, Mailer};
pub use crate::websocket::{BroadcastMessage, Channel, WebSocketHandler, WebSocketManager};

pub use syntara_orm::connection::{connect, DatabaseConfig as OrmDatabaseConfig};
pub use syntara_orm::query::Value as OrmValue;
pub use syntara_orm::schema::Schema;
pub use syntara_orm::seeder::{Factory, Seeder, SeederRunner};
pub use syntara_orm::{ConnectionPool, Model, OrmError, OrmResult, SoftDelete};

pub use async_trait::async_trait;

pub use axum::extract::{Json, Path, Query, State};
pub use axum::http::StatusCode;
pub use axum::response::{IntoResponse, Response};
pub use axum::routing::{delete, get, patch, post, put};
pub use axum::Router;

pub use serde::{Deserialize, Serialize};
pub use serde_json::{json, Value as JsonValue};
