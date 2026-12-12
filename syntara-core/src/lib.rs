pub mod app;
pub mod auth;
pub mod config;
pub mod controller;
pub mod error;
pub mod events;
pub mod jobs;
pub mod logging;
pub mod mail;
pub mod middleware;
pub mod prelude;
pub mod request;
pub mod response;
pub mod router;
pub mod validation;
pub mod websocket;

pub use app::{AppConfig, AppState, SyntaraApp};
pub use config::Config;
pub use controller::Controller;
pub use error::SyntaraError;
pub use router::SyntaraRouter;

pub struct Syntara;

impl Syntara {
    pub fn create() -> SyntaraApp {
        SyntaraApp::new()
    }

    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

pub type Result<T> = std::result::Result<T, SyntaraError>;
