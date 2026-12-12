use syntara_core::prelude::*;
use crate::routes;
use crate::app;

pub async fn create_app() -> Result<SyntaraApp, Box<dyn std::error::Error>> {
    let router = SyntaraRouter::new()
        .get("/", app::http::controllers::home_controller::index)
        .get("/health", app::http::controllers::health_controller::check)
        .group("/api/v1", routes::api::register)
        .group("", routes::web::register);

    let app = SyntaraApp::new()
        .with_config_file(".".into())?
        .register_routes(router);

    Ok(app)
}
