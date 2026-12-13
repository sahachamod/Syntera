use crate::config::{Config, CorsConfig, CryptoConfig, DatabaseConfig, ServerConfig};
use crate::error::SyntaraError;
use crate::logging;
use crate::router::SyntaraRouter;
use axum::Router;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use syntara_orm::ConnectionPool;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub app_config: Arc<AppConfig>,
    /// The application's database connection, if `database.driver` names a
    /// backend `syntara-orm` implements (postgres, mysql/mariadb, sqlite,
    /// mongodb, redis) and the connection succeeded. `None` otherwise — use
    /// [`AppState::db`] for a handler-friendly error instead of matching on
    /// this directly.
    pub db: Option<ConnectionPool>,
}

impl AppState {
    /// The database connection, or a [`SyntaraError::Internal`] naming why it
    /// isn't available (no driver for the configured `database.driver`, or no
    /// database was configured at all).
    pub fn db(&self) -> Result<&ConnectionPool, SyntaraError> {
        self.db
            .as_ref()
            .ok_or_else(|| SyntaraError::Internal("No database connection configured".into()))
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub cors: CorsConfig,
    pub crypto: CryptoConfig,
    pub base_path: PathBuf,
    pub env: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            cors: CorsConfig::default(),
            crypto: CryptoConfig::default(),
            base_path: std::env::current_dir().unwrap_or_default(),
            env: "development".into(),
        }
    }
}

pub struct SyntaraApp {
    config: AppConfig,
    router: Router<AppState>,
    state: Option<AppState>,
}

impl SyntaraApp {
    pub fn new() -> Self {
        Self {
            config: AppConfig::default(),
            router: Router::new(),
            state: None,
        }
    }

    pub fn configure(mut self, config: AppConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_config_file(mut self, base_path: PathBuf) -> Result<Self, SyntaraError> {
        let config = Config::load(&base_path)?;
        self.config.server = config.server();
        self.config.database = config.database();
        self.config.cors = config.cors();
        self.config.crypto = config.crypto();
        self.config.base_path = base_path;
        self.config.env = std::env::var("SYNTARA_ENV").unwrap_or_else(|_| "development".into());

        self.state = Some(AppState {
            config,
            app_config: Arc::new(self.config.clone()),
            db: None,
        });
        Ok(self)
    }

    pub fn register_routes(mut self, syntara_router: SyntaraRouter) -> Self {
        self.router = self.router.merge(syntara_router.into_axum_router());
        self
    }

    pub fn with_router(mut self, f: impl FnOnce(Router<AppState>) -> Router<AppState>) -> Self {
        self.router = f(self.router);
        self
    }

    pub fn with_database(mut self, config: DatabaseConfig) -> Self {
        self.config.database = config;
        self
    }

    pub fn with_crypto(mut self, config: CryptoConfig) -> Self {
        self.config.crypto = config;
        self
    }

    pub fn with_cors(mut self, config: CorsConfig) -> Self {
        self.config.cors = config;
        self
    }

    fn build_cors_layer(&self) -> CorsLayer {
        use axum::http::{HeaderName, Method};
        use std::str::FromStr;
        use tower_http::cors::Any;

        let cors = &self.config.cors;

        let mut layer = CorsLayer::new().max_age(std::time::Duration::from_secs(cors.max_age_secs));

        if cors.allowed_origins.contains(&"*".to_string()) {
            layer = layer.allow_origin(Any);
        } else {
            let origins: Vec<_> = cors
                .allowed_origins
                .iter()
                .filter_map(|o| o.parse().ok())
                .collect();
            layer = layer.allow_origin(origins);
        }

        let methods: Vec<Method> = cors
            .allowed_methods
            .iter()
            .filter_map(|m| Method::from_str(m).ok())
            .collect();
        layer = layer.allow_methods(methods);

        if cors.allowed_headers.contains(&"*".to_string()) {
            layer = layer.allow_headers(Any);
        } else {
            let headers: Vec<HeaderName> = cors
                .allowed_headers
                .iter()
                .filter_map(|h| HeaderName::from_str(h).ok())
                .collect();
            layer = layer.allow_headers(headers);
        }

        if cors.allow_credentials {
            layer = layer.allow_credentials(true);
        }

        layer
    }

    /// Connects to the database named by `database.driver`. Returns `Ok(None)`
    /// (not an error) when `driver` doesn't name a backend `syntara-orm`
    /// implements yet, so apps that don't need a database — or that selected
    /// one of the scaffolding-only driver names — can still start. A
    /// configured, implemented driver that fails to actually connect (bad
    /// credentials, unreachable host, etc.) is a real startup error.
    async fn connect_database(
        database: &DatabaseConfig,
    ) -> Result<Option<ConnectionPool>, SyntaraError> {
        let Some(url) = database.connection_url() else {
            tracing::warn!(
                "database.driver = \"{}\" has no built-in syntara-orm driver; Model-based database access will be unavailable",
                database.driver
            );
            return Ok(None);
        };

        let orm_config = syntara_orm::connection::DatabaseConfig::new(&url)
            .map_err(|e| SyntaraError::Config(format!("Invalid database configuration: {e}")))?;

        let pool = syntara_orm::connection::connect(&orm_config)
            .await
            .map_err(|e| SyntaraError::Internal(format!("Failed to connect to database: {e}")))?;

        Ok(Some(pool))
    }

    pub async fn serve(self) -> Result<(), SyntaraError> {
        logging::init_default();

        let addr = format!("{}:{}", self.config.server.host, self.config.server.port);
        let socket_addr: SocketAddr = addr
            .parse()
            .map_err(|e| SyntaraError::Config(format!("Invalid server address: {e}")))?;

        let cors_layer = self.build_cors_layer();
        let body_limit = self.config.server.body_limit_bytes;
        let timeout_secs = self.config.server.request_timeout_secs;
        let router = self.router;
        let app_config = self.config;

        let mut state = match self.state {
            Some(state) => state,
            None => {
                let config = match Config::load(&app_config.base_path) {
                    Ok(config) => config,
                    Err(_) => Config::load(std::path::Path::new("."))
                        .map_err(|e| SyntaraError::Config(format!("Failed to load config: {e}")))?,
                };
                AppState {
                    config,
                    app_config: Arc::new(app_config.clone()),
                    db: None,
                }
            }
        };

        state.db = Self::connect_database(&app_config.database).await?;

        let app = router
            .layer(CompressionLayer::new())
            .layer(cors_layer)
            .layer(TraceLayer::new_for_http())
            .layer(tower_http::limit::RequestBodyLimitLayer::new(body_limit))
            .layer(tower_http::timeout::TimeoutLayer::with_status_code(
                axum::http::StatusCode::REQUEST_TIMEOUT,
                std::time::Duration::from_secs(timeout_secs),
            ))
            .with_state(state);

        tracing::info!("Syntara server listening on {}", socket_addr);
        tracing::info!(
            "Environment: {}",
            std::env::var("SYNTARA_ENV").unwrap_or_else(|_| "development".into())
        );

        let listener = TcpListener::bind(socket_addr)
            .await
            .map_err(|e| SyntaraError::Internal(format!("Failed to bind: {e}")))?;

        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .map_err(|e| SyntaraError::Internal(format!("Server error: {e}")))?;

        tracing::info!("Server shut down gracefully");
        Ok(())
    }
}

impl Default for SyntaraApp {
    fn default() -> Self {
        Self::new()
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Shutdown signal received");
}
