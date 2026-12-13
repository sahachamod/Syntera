use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use std::str::FromStr;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

#[derive(Debug, Serialize)]
pub struct Meta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_next: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_prev: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub success: bool,
    pub data: Vec<T>,
    pub pagination: PaginationInfo,
}

#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_prev: bool,
}

impl PaginationInfo {
    pub fn new(page: u64, per_page: u64, total: u64) -> Self {
        let total_pages = if total == 0 {
            0
        } else {
            total.div_ceil(per_page)
        };
        Self {
            page,
            per_page,
            total,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, page: u64, per_page: u64, total: u64) -> Self {
        Self {
            success: true,
            data,
            pagination: PaginationInfo::new(page, per_page, total),
        }
    }
}

pub struct SyntaraResponse {
    status: StatusCode,
    headers: Vec<(String, String)>,
    body: ResponseBody,
}

enum ResponseBody {
    Json(serde_json::Value),
    Html(String),
    Empty,
    Redirect(String),
}

impl SyntaraResponse {
    pub fn ok() -> ResponseBuilder {
        ResponseBuilder::new().status(StatusCode::OK)
    }

    pub fn created() -> ResponseBuilder {
        ResponseBuilder::new().status(StatusCode::CREATED)
    }

    pub fn no_content() -> Self {
        Self {
            status: StatusCode::NO_CONTENT,
            headers: Vec::new(),
            body: ResponseBody::Empty,
        }
    }

    pub fn redirect(url: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FOUND,
            headers: Vec::new(),
            body: ResponseBody::Redirect(url.into()),
        }
    }

    pub fn permanent_redirect(url: impl Into<String>) -> Self {
        Self {
            status: StatusCode::MOVED_PERMANENTLY,
            headers: Vec::new(),
            body: ResponseBody::Redirect(url.into()),
        }
    }
}

impl IntoResponse for SyntaraResponse {
    fn into_response(self) -> Response {
        match self.body {
            ResponseBody::Redirect(url) => axum::response::Redirect::to(&url).into_response(),
            ResponseBody::Empty => {
                let mut resp = self.status.into_response();
                apply_headers(&mut resp, &self.headers);
                resp
            }
            ResponseBody::Json(value) => {
                let mut resp = (self.status, Json(value)).into_response();
                apply_headers(&mut resp, &self.headers);
                resp
            }
            ResponseBody::Html(content) => {
                let mut resp = (self.status, axum::response::Html(content)).into_response();
                apply_headers(&mut resp, &self.headers);
                resp
            }
        }
    }
}

fn apply_headers(resp: &mut Response, headers: &[(String, String)]) {
    for (k, v) in headers {
        if let (Ok(name), Ok(val)) = (HeaderName::from_str(k), HeaderValue::from_str(v)) {
            resp.headers_mut().insert(name, val);
        }
    }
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

    pub fn json<T: Serialize>(self, data: T) -> SyntaraResponse {
        SyntaraResponse {
            status: self.status,
            headers: self.headers,
            body: ResponseBody::Json(serde_json::to_value(data).unwrap_or_default()),
        }
    }

    pub fn html(self, content: impl Into<String>) -> SyntaraResponse {
        SyntaraResponse {
            status: self.status,
            headers: self.headers,
            body: ResponseBody::Html(content.into()),
        }
    }

    pub fn empty(self) -> SyntaraResponse {
        SyntaraResponse {
            status: self.status,
            headers: self.headers,
            body: ResponseBody::Empty,
        }
    }
}

impl Default for ResponseBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_computes_total_pages() {
        let info = PaginationInfo::new(1, 10, 95);
        assert_eq!(info.total_pages, 10);
    }

    #[test]
    fn pagination_exact_multiple_has_no_extra_page() {
        let info = PaginationInfo::new(1, 10, 100);
        assert_eq!(info.total_pages, 10);
    }

    #[test]
    fn pagination_zero_total_has_zero_pages_and_no_next() {
        let info = PaginationInfo::new(1, 10, 0);
        assert_eq!(info.total_pages, 0);
        assert!(!info.has_next);
        assert!(!info.has_prev);
    }

    #[test]
    fn pagination_has_prev_only_after_first_page() {
        assert!(!PaginationInfo::new(1, 10, 100).has_prev);
        assert!(PaginationInfo::new(2, 10, 100).has_prev);
    }

    #[test]
    fn pagination_has_next_until_last_page() {
        let info = PaginationInfo::new(1, 10, 25);
        assert_eq!(info.total_pages, 3);
        assert!(info.has_next);

        let last = PaginationInfo::new(3, 10, 25);
        assert!(!last.has_next);
    }

    #[test]
    fn paginated_response_wraps_data_with_pagination() {
        let resp = PaginatedResponse::new(vec![1, 2, 3], 1, 10, 3);
        assert!(resp.success);
        assert_eq!(resp.data, vec![1, 2, 3]);
        assert_eq!(resp.pagination.total_pages, 1);
    }
}
