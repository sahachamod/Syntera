//! The single import most Syntara applications need:
//! `use syntara_core::prelude::*;`
//!
//! Re-exports the application bootstrap types, configuration structs, error type,
//! router, and the `axum`/`serde_json` pieces used in nearly every handler, so
//! route and controller modules rarely need their own extra `use` statements.

pub use crate::app::{AppConfig, AppState, SyntaraApp};
pub use crate::config::{
    AuthConfig, Config, CorsConfig, CryptoConfig, DatabaseConfig, MailConfig, ServerConfig,
};
pub use crate::controller::Controller;
pub use crate::error::SyntaraError;
pub use crate::router::SyntaraRouter;
pub use crate::Syntara;

pub use axum::extract::{Json, Path, Query, State};
pub use axum::http::StatusCode;
pub use axum::response::{IntoResponse, Response};
pub use axum::routing::{delete, get, patch, post, put};
pub use axum::Router;

pub use serde::{Deserialize, Serialize};
pub use serde_json::{json, Value as JsonValue};

/// For implementing the framework's async traits (`Controller`, `Job`,
/// `EventListener`, `WebSocketHandler`) without a direct `async-trait` dependency.
pub use async_trait::async_trait;
