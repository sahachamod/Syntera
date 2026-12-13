use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum SyntaraError {
    #[error("Validation failed: {message}")]
    Validation {
        message: String,
        fields: HashMap<String, Vec<String>>,
    },

    #[error("Authentication required: {0}")]
    Auth(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Cryptography error: {0}")]
    Crypto(String),

    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Rate limit exceeded")]
    RateLimit,

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Debug, Serialize)]
struct ErrorDetail {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<serde_json::Value>,
}

impl SyntaraError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::Validation { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Auth(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Crypto(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::RateLimit => StatusCode::TOO_MANY_REQUESTS,
            Self::Config(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    fn error_code(&self) -> &str {
        match self {
            Self::Validation { .. } => "VALIDATION_ERROR",
            Self::Auth(_) => "AUTH_ERROR",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Database(_) => "DATABASE_ERROR",
            Self::Crypto(_) => "CRYPTO_ERROR",
            Self::Internal(_) => "INTERNAL_ERROR",
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::RateLimit => "RATE_LIMIT_EXCEEDED",
            Self::Config(_) => "CONFIG_ERROR",
            Self::ServiceUnavailable(_) => "SERVICE_UNAVAILABLE",
        }
    }

    pub fn validation(message: impl Into<String>, fields: HashMap<String, Vec<String>>) -> Self {
        Self::Validation {
            message: message.into(),
            fields,
        }
    }

    pub fn validation_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        let mut fields = HashMap::new();
        fields.insert(field.into(), vec![message.into()]);
        Self::Validation {
            message: "Validation failed".into(),
            fields,
        }
    }
}

impl From<syntara_orm::OrmError> for SyntaraError {
    fn from(err: syntara_orm::OrmError) -> Self {
        match err {
            syntara_orm::OrmError::NotFound => SyntaraError::NotFound("Resource not found".into()),
            syntara_orm::OrmError::ValidationError(msg) => SyntaraError::BadRequest(msg),
            other => SyntaraError::Database(other.to_string()),
        }
    }
}

impl IntoResponse for SyntaraError {
    fn into_response(self) -> Response {
        let details = match &self {
            SyntaraError::Validation { fields, .. } => {
                Some(serde_json::to_value(fields).unwrap_or_default())
            }
            _ => None,
        };

        let status = self.status_code();
        let body = ErrorBody {
            error: ErrorDetail {
                code: self.error_code().to_string(),
                message: self.to_string(),
                details,
            },
        };

        (status, axum::Json(body)).into_response()
    }
}

#[async_trait::async_trait]
pub trait ErrorHandler: Send + Sync + 'static {
    async fn handle(&self, error: SyntaraError) -> Response;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_and_error_codes_match_expected_mapping() {
        let cases: Vec<(SyntaraError, StatusCode, &str)> = vec![
            (
                SyntaraError::validation_field("name", "required"),
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                SyntaraError::Auth("x".into()),
                StatusCode::UNAUTHORIZED,
                "AUTH_ERROR",
            ),
            (
                SyntaraError::Forbidden("x".into()),
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
            ),
            (
                SyntaraError::NotFound("x".into()),
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
            ),
            (
                SyntaraError::Database("x".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "DATABASE_ERROR",
            ),
            (
                SyntaraError::BadRequest("x".into()),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (
                SyntaraError::RateLimit,
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMIT_EXCEEDED",
            ),
            (
                SyntaraError::ServiceUnavailable("x".into()),
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
            ),
        ];

        for (err, expected_status, expected_code) in cases {
            assert_eq!(err.status_code(), expected_status, "{err}");
            assert_eq!(err.error_code(), expected_code, "{err}");
        }
    }

    #[test]
    fn into_response_status_matches_status_code() {
        let err = SyntaraError::Forbidden("nope".into());
        let expected = err.status_code();
        let response = err.into_response();
        assert_eq!(response.status(), expected);
    }

    #[test]
    fn validation_field_wraps_single_message_for_field() {
        let err = SyntaraError::validation_field("email", "must be valid");
        match err {
            SyntaraError::Validation { fields, .. } => {
                assert_eq!(
                    fields.get("email").unwrap(),
                    &vec!["must be valid".to_string()]
                );
            }
            _ => panic!("expected Validation variant"),
        }
    }
}
