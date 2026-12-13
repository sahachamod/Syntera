use axum::body::Body;
use axum::http::{header, HeaderValue, Request, Response, StatusCode};
use axum::middleware::Next;
use std::time::Duration;

pub async fn security_headers(request: Request<Body>, next: Next) -> Response<Body> {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        "X-XSS-Protection",
        HeaderValue::from_static("1; mode=block"),
    );
    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=31536000; includeSubDomains; preload"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "Permissions-Policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        "X-Permitted-Cross-Domain-Policies",
        HeaderValue::from_static("none"),
    );

    response
}

pub async fn request_id(mut request: Request<Body>, next: Next) -> Response<Body> {
    let id = uuid::Uuid::new_v4().to_string();
    request
        .headers_mut()
        .insert("X-Request-Id", HeaderValue::from_str(&id).unwrap());

    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("X-Request-Id", HeaderValue::from_str(&id).unwrap());

    response
}

pub async fn request_logging(request: Request<Body>, next: Next) -> Response<Body> {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = std::time::Instant::now();

    let request_id = request
        .headers()
        .get("X-Request-Id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();

    tracing::info!(
        request_id = %request_id,
        method = %method,
        path = %uri.path(),
        "Request started"
    );

    let response = next.run(request).await;
    let duration = start.elapsed();

    tracing::info!(
        request_id = %request_id,
        method = %method,
        path = %uri.path(),
        status = %response.status().as_u16(),
        duration_ms = %duration.as_millis(),
        "Request completed"
    );

    response
}

#[derive(Clone)]
pub struct RateLimitConfig {
    pub requests_per_window: u32,
    pub window: Duration,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            requests_per_window: 100,
            window: Duration::from_secs(60),
        }
    }
}

use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct RateLimiter {
    requests: Arc<DashMap<String, (u32, std::time::Instant)>>,
    config: RateLimitConfig,
}

impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            requests: Arc::new(DashMap::new()),
            config,
        }
    }

    fn check(&self, key: &str) -> bool {
        let now = std::time::Instant::now();
        let mut entry = self.requests.entry(key.to_string()).or_insert((0, now));
        let (count, window_start) = entry.value_mut();

        if now.duration_since(*window_start) > self.config.window {
            *count = 1;
            *window_start = now;
            true
        } else if *count < self.config.requests_per_window {
            *count += 1;
            true
        } else {
            false
        }
    }
}

pub async fn rate_limit(
    limiter: axum::extract::Extension<RateLimiter>,
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let ip = request
        .headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or("unknown").trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    if limiter.check(&ip) {
        next.run(request).await
    } else {
        Response::builder()
            .status(StatusCode::TOO_MANY_REQUESTS)
            .header("Retry-After", "60")
            .body(Body::from(
                serde_json::json!({
                    "error": {
                        "code": "RATE_LIMITED",
                        "message": "Too many requests"
                    }
                })
                .to_string(),
            ))
            .unwrap()
    }
}

pub async fn not_found_handler() -> (StatusCode, axum::Json<serde_json::Value>) {
    (
        StatusCode::NOT_FOUND,
        axum::Json(serde_json::json!({
            "error": {
                "code": "NOT_FOUND",
                "message": "The requested resource was not found"
            }
        })),
    )
}

pub async fn method_not_allowed() -> (StatusCode, axum::Json<serde_json::Value>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        axum::Json(serde_json::json!({
            "error": {
                "code": "METHOD_NOT_ALLOWED",
                "message": "Method not allowed for this resource"
            }
        })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limiter(requests_per_window: u32) -> RateLimiter {
        RateLimiter::new(RateLimitConfig {
            requests_per_window,
            window: Duration::from_secs(60),
        })
    }

    #[test]
    fn allows_requests_up_to_the_limit() {
        let limiter = limiter(3);
        assert!(limiter.check("1.1.1.1"));
        assert!(limiter.check("1.1.1.1"));
        assert!(limiter.check("1.1.1.1"));
    }

    #[test]
    fn blocks_requests_beyond_the_limit() {
        let limiter = limiter(2);
        assert!(limiter.check("1.1.1.1"));
        assert!(limiter.check("1.1.1.1"));
        assert!(!limiter.check("1.1.1.1"));
    }

    #[test]
    fn tracks_each_key_independently() {
        let limiter = limiter(1);
        assert!(limiter.check("1.1.1.1"));
        assert!(!limiter.check("1.1.1.1"));
        // A different key has its own, unused budget.
        assert!(limiter.check("2.2.2.2"));
    }

    #[test]
    fn default_config_allows_one_hundred_per_minute() {
        let config = RateLimitConfig::default();
        assert_eq!(config.requests_per_window, 100);
        assert_eq!(config.window, Duration::from_secs(60));
    }
}
