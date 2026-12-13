//! Core web framework for Syntara: Axum-based HTTP routing, JWT auth and guards,
//! validation, structured errors, rate limiting, mail, jobs, and WebSocket support.
//!
//! Most applications only need `syntara_core::prelude::*`, which re-exports the
//! commonly used types (`SyntaraApp`, `Config`, `SyntaraError`, routing helpers from
//! `axum`, and `serde_json` helpers) in one place.

pub mod app;
pub mod auth;
pub mod config;
pub mod controller;
pub mod error;
pub mod events;
pub mod http;
pub mod jobs;
pub mod logging;
pub mod mail;
pub mod prelude;
pub mod validation;
pub mod websocket;

// Flat aliases for the modules now grouped under `http`, kept so existing
// `syntara_core::router`/`request`/`response`/`middleware` imports keep working.
pub use http::{middleware, request, response, router};

pub use app::{AppConfig, AppState, SyntaraApp};
pub use config::Config;
pub use controller::Controller;
pub use error::SyntaraError;
pub use router::SyntaraRouter;

/// Entry point for bootstrapping a Syntara application.
pub struct Syntara;

impl Syntara {
    /// Creates a new [`SyntaraApp`] with default configuration.
    pub fn create() -> SyntaraApp {
        SyntaraApp::new()
    }

    /// Returns the version of the `syntara-core` crate.
    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

/// Convenience alias for a `Result` whose error type is [`SyntaraError`].
pub type Result<T> = std::result::Result<T, SyntaraError>;
