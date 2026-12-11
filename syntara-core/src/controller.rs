use crate::app::AppState;
use crate::error::SyntaraError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use std::collections::HashMap;

#[async_trait::async_trait]
pub trait Controller: Send + Sync + 'static {
    async fn index(
        self: std::sync::Arc<Self>,
        _state: State<AppState>,
        _query: Query<HashMap<String, String>>,
    ) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    async fn show(
        self: std::sync::Arc<Self>,
        _state: State<AppState>,
        _path: Path<String>,
    ) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    async fn create(self: std::sync::Arc<Self>, _state: State<AppState>) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    async fn store(
        self: std::sync::Arc<Self>,
        _state: State<AppState>,
        _body: Json<serde_json::Value>,
    ) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    async fn update(
        self: std::sync::Arc<Self>,
        _state: State<AppState>,
        _path: Path<String>,
        _body: Json<serde_json::Value>,
    ) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    async fn destroy(
        self: std::sync::Arc<Self>,
        _state: State<AppState>,
        _path: Path<String>,
    ) -> Response {
        StatusCode::NOT_IMPLEMENTED.into_response()
    }
}

pub type JsonResponse<T> = Result<Json<ApiResponse<T>>, SyntaraError>;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ResponseMeta>,
}

#[derive(Debug, Serialize)]
pub struct ResponseMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<u64>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Json<Self> {
        Json(Self {
            success: true,
            data: Some(data),
            error: None,
            meta: None,
        })
    }

    pub fn success_with_meta(data: T, meta: ResponseMeta) -> Json<Self> {
        Json(Self {
            success: true,
            data: Some(data),
            error: None,
            meta: Some(meta),
        })
    }

    pub fn error(message: impl Into<String>) -> Json<Self> {
        Json(Self {
            success: false,
            data: None,
            error: Some(message.into()),
            meta: None,
        })
    }
}

pub fn ok<T: Serialize>(data: T) -> Response {
    (StatusCode::OK, Json(ApiResponse::<T>::success(data).0)).into_response()
}

pub fn created<T: Serialize>(data: T) -> Response {
    (StatusCode::CREATED, Json(ApiResponse::<T>::success(data).0)).into_response()
}

pub fn no_content() -> Response {
    StatusCode::NO_CONTENT.into_response()
}

pub fn bad_request(msg: impl Into<String>) -> Response {
    SyntaraError::BadRequest(msg.into()).into_response()
}

pub fn unauthorized() -> Response {
    SyntaraError::Auth("Unauthorized".into()).into_response()
}

pub fn forbidden() -> Response {
    SyntaraError::Forbidden("Access denied".into()).into_response()
}

pub fn not_found() -> Response {
    SyntaraError::NotFound("Resource not found".into()).into_response()
}

pub fn internal_error() -> Response {
    SyntaraError::Internal("Internal server error".into()).into_response()
}

pub struct ResponseBuilder {
    status: StatusCode,
    headers: Vec<(String, String)>,
}

impl ResponseBuilder {
    pub fn new() -> Self {
        Self {
            status: StatusCode::OK,
            headers: Vec::new(),
        }
    }

    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    pub fn json<T: Serialize>(self, data: T) -> Response {
        let mut resp = (self.status, Json(data)).into_response();
        for (k, v) in self.headers {
            if let (Ok(name), Ok(val)) = (
                axum::http::HeaderName::try_from(k),
                axum::http::HeaderValue::try_from(v),
            ) {
                resp.headers_mut().insert(name, val);
            }
        }
        resp
    }

    pub fn html(self, content: String) -> Response {
        let mut resp = axum::response::Html(content).into_response();
        *resp.status_mut() = self.status;
        for (k, v) in self.headers {
            if let (Ok(name), Ok(val)) = (
                axum::http::HeaderName::try_from(k),
                axum::http::HeaderValue::try_from(v),
            ) {
                resp.headers_mut().insert(name, val);
            }
        }
        resp
    }

    pub fn redirect(self, url: &str) -> Response {
        axum::response::Redirect::to(url).into_response()
    }
}

impl Default for ResponseBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub fn respond() -> ResponseBuilder {
    ResponseBuilder::new()
}
