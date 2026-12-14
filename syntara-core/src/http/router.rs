use crate::app::AppState;
use crate::controller::Controller;
use axum::handler::Handler;
use axum::routing::{self, MethodRouter};
use axum::Router;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct RouteInfo {
    pub method: String,
    pub path: String,
    pub name: Option<String>,
}

pub struct SyntaraRouter {
    router: Router<AppState>,
    routes: Vec<RouteInfo>,
    prefix: String,
}

impl SyntaraRouter {
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            routes: Vec::new(),
            prefix: String::new(),
        }
    }

    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState> + Clone + Send + 'static,
        T: 'static,
    {
        let full_path = self.full_path(path);
        self.routes.push(RouteInfo {
            method: "GET".into(),
            path: full_path.clone(),
            name: None,
        });
        self.router = self.router.route(&full_path, routing::get(handler));
        self
    }

    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState> + Clone + Send + 'static,
        T: 'static,
    {
        let full_path = self.full_path(path);
        self.routes.push(RouteInfo {
            method: "POST".into(),
            path: full_path.clone(),
            name: None,
        });
        self.router = self.router.route(&full_path, routing::post(handler));
        self
    }

    pub fn put<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState> + Clone + Send + 'static,
        T: 'static,
    {
        let full_path = self.full_path(path);
        self.routes.push(RouteInfo {
            method: "PUT".into(),
            path: full_path.clone(),
            name: None,
        });
        self.router = self.router.route(&full_path, routing::put(handler));
        self
    }

    pub fn patch<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState> + Clone + Send + 'static,
        T: 'static,
    {
        let full_path = self.full_path(path);
        self.routes.push(RouteInfo {
            method: "PATCH".into(),
            path: full_path.clone(),
            name: None,
        });
        self.router = self.router.route(&full_path, routing::patch(handler));
        self
    }

    pub fn delete<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState> + Clone + Send + 'static,
        T: 'static,
    {
        let full_path = self.full_path(path);
        self.routes.push(RouteInfo {
            method: "DELETE".into(),
            path: full_path.clone(),
            name: None,
        });
        self.router = self.router.route(&full_path, routing::delete(handler));
        self
    }

    pub fn route(mut self, path: &str, method_router: MethodRouter<AppState>) -> Self {
        let full_path = self.full_path(path);
        self.router = self.router.route(&full_path, method_router);
        self
    }

    pub fn group(
        mut self,
        prefix: &str,
        builder: impl FnOnce(SyntaraRouter) -> SyntaraRouter,
    ) -> Self {
        let sub = SyntaraRouter {
            router: Router::new(),
            routes: Vec::new(),
            prefix: format!("{}{}", self.prefix, prefix),
        };
        let built = builder(sub);
        self.routes.extend(built.routes);
        self.router = self.router.merge(built.router);
        self
    }

    pub fn middleware<L>(mut self, layer: L) -> Self
    where
        L: tower::Layer<axum::routing::Route> + Clone + Send + Sync + 'static,
        L::Service: axum::body::HttpBody
            + tower::Service<
                axum::http::Request<axum::body::Body>,
                Response = axum::http::Response<axum::body::Body>,
                Error = std::convert::Infallible,
            > + Clone
            + Send
            + 'static,
        <L::Service as tower::Service<axum::http::Request<axum::body::Body>>>::Future:
            Send + 'static,
    {
        self.router = self.router.layer(layer);
        self
    }

    pub fn resource(mut self, name: &str, controller: Arc<dyn Controller>) -> Self {
        let base = self.full_path(&format!("/{name}"));
        // axum 0.7 path parameters are `:name`; `{name}` is axum 0.8 syntax and
        // would be matched as a literal segment here.
        let item = format!("{base}/:id");

        let c = controller.clone();
        self.router = self
            .router
            .route(&base, routing::get(move |s, q| c.clone().index(s, q)));

        let c = controller.clone();
        self.router = self.router.route(
            &format!("{base}/create"),
            routing::get(move |s| c.clone().create(s)),
        );

        let c = controller.clone();
        self.router = self
            .router
            .route(&base, routing::post(move |s, b| c.clone().store(s, b)));

        let c = controller.clone();
        self.router = self
            .router
            .route(&item, routing::get(move |s, p| c.clone().show(s, p)));

        let c = controller.clone();
        self.router = self.router.route(
            &item,
            routing::put(move |s, p, b| c.clone().update(s, p, b)),
        );

        let c = controller;
        self.router = self
            .router
            .route(&item, routing::delete(move |s, p| c.clone().destroy(s, p)));

        for (method, path) in [
            ("GET", base.clone()),
            ("GET", format!("{base}/create")),
            ("POST", base.clone()),
            ("GET", item.clone()),
            ("PUT", item.clone()),
            ("DELETE", item),
        ] {
            self.routes.push(RouteInfo {
                method: method.into(),
                path,
                name: Some(name.into()),
            });
        }

        self
    }

    pub fn list_routes(&self) -> &[RouteInfo] {
        &self.routes
    }

    pub fn into_axum_router(self) -> Router<AppState> {
        self.router
    }

    fn full_path(&self, path: &str) -> String {
        if self.prefix.is_empty() {
            path.to_string()
        } else {
            format!("{}{}", self.prefix, path)
        }
    }
}

impl Default for SyntaraRouter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppConfig;
    use crate::config::Config;
    use axum::body::Body;
    use axum::extract::{Path, Query, State};
    use axum::http::{Request, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::Json;
    use std::collections::HashMap;
    use tower::ServiceExt;

    struct Users;

    #[async_trait::async_trait]
    impl Controller for Users {
        async fn index(
            self: Arc<Self>,
            _state: State<AppState>,
            _query: Query<HashMap<String, String>>,
        ) -> Response {
            "index".into_response()
        }

        async fn show(
            self: Arc<Self>,
            _state: State<AppState>,
            Path(id): Path<String>,
        ) -> Response {
            format!("show {id}").into_response()
        }

        async fn create(self: Arc<Self>, _state: State<AppState>) -> Response {
            "create form".into_response()
        }

        async fn update(
            self: Arc<Self>,
            _state: State<AppState>,
            Path(id): Path<String>,
            _body: Json<serde_json::Value>,
        ) -> Response {
            format!("update {id}").into_response()
        }

        async fn destroy(
            self: Arc<Self>,
            _state: State<AppState>,
            Path(id): Path<String>,
        ) -> Response {
            format!("destroy {id}").into_response()
        }
    }

    fn state() -> AppState {
        // A directory with no config files: every source is optional.
        let dir = std::env::temp_dir().join("syntara-router-tests-no-config");
        AppState {
            config: Config::load(&dir).unwrap(),
            app_config: Arc::new(AppConfig::default()),
            db: None,
        }
    }

    async fn call(router: SyntaraRouter, method: &str, uri: &str) -> (StatusCode, String) {
        let app = router.into_axum_router().with_state(state());
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    fn users() -> SyntaraRouter {
        SyntaraRouter::new().resource("users", Arc::new(Users))
    }

    #[tokio::test]
    async fn resource_item_routes_match_an_id_segment() {
        assert_eq!(
            call(users(), "GET", "/users/5").await,
            (StatusCode::OK, "show 5".into())
        );
        assert_eq!(
            call(users(), "PUT", "/users/5").await,
            (StatusCode::OK, "update 5".into())
        );
        assert_eq!(
            call(users(), "DELETE", "/users/5").await,
            (StatusCode::OK, "destroy 5".into())
        );
    }

    #[tokio::test]
    async fn resource_collection_routes_and_create_form_still_match() {
        assert_eq!(
            call(users(), "GET", "/users").await,
            (StatusCode::OK, "index".into())
        );
        // The static `create` segment wins over the `:id` parameter.
        assert_eq!(
            call(users(), "GET", "/users/create").await,
            (StatusCode::OK, "create form".into())
        );
        // `store` keeps its default body, but the route exists.
        assert_eq!(
            call(users(), "POST", "/users").await.0,
            StatusCode::NOT_IMPLEMENTED
        );
    }

    #[tokio::test]
    async fn resource_inside_a_group_uses_the_group_prefix() {
        let router = SyntaraRouter::new().group("/api", |r| r.resource("users", Arc::new(Users)));
        assert_eq!(
            call(router, "GET", "/api/users/42").await,
            (StatusCode::OK, "show 42".into())
        );
    }

    #[test]
    fn list_routes_reports_axum_path_syntax() {
        let router = users();
        let paths: Vec<_> = router
            .list_routes()
            .iter()
            .map(|r| format!("{} {}", r.method, r.path))
            .collect();
        assert_eq!(
            paths,
            [
                "GET /users",
                "GET /users/create",
                "POST /users",
                "GET /users/:id",
                "PUT /users/:id",
                "DELETE /users/:id",
            ]
        );
    }
}
