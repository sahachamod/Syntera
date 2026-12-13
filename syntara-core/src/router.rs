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
        let item = format!("{base}/{{id}}");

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
