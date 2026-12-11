use crate::auth::AuthUser;
use crate::error::SyntaraError;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use axum::http::HeaderMap;
use axum::Json;
use serde::de::DeserializeOwned;
use validator::Validate;

pub struct ValidatedJson<T>(pub T);

#[async_trait::async_trait]
impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
{
    type Rejection = SyntaraError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state).await.map_err(|e| {
            SyntaraError::BadRequest(format!("Invalid JSON: {e}"))
        })?;

        value.validate().map_err(|e| {
            let mut fields = std::collections::HashMap::new();
            for (field, errors) in e.field_errors() {
                let messages: Vec<String> = errors
                    .iter()
                    .map(|e| {
                        e.message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| format!("Validation failed for {field}"))
                    })
                    .collect();
                fields.insert(field.to_string(), messages);
            }
            SyntaraError::Validation {
                message: "Validation failed".into(),
                fields,
            }
        })?;

        Ok(ValidatedJson(value))
    }
}

pub struct ValidatedQuery<T>(pub T);

#[async_trait::async_trait]
impl<S, T> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = SyntaraError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let query = parts.uri.query().unwrap_or_default();
        let value: T =
            serde_urlencoded::from_str(query).map_err(|e| SyntaraError::BadRequest(e.to_string()))?;

        value.validate().map_err(|e| {
            let mut fields = std::collections::HashMap::new();
            for (field, errors) in e.field_errors() {
                let messages: Vec<String> = errors
                    .iter()
                    .map(|err| {
                        err.message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| format!("Validation failed for {field}"))
                    })
                    .collect();
                fields.insert(field.to_string(), messages);
            }
            SyntaraError::Validation {
                message: "Query validation failed".into(),
                fields,
            }
        })?;

        Ok(ValidatedQuery(value))
    }
}

pub fn bearer_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string())
}

pub fn client_ip(headers: &HeaderMap, peer_addr: Option<std::net::SocketAddr>) -> String {
    if let Some(forwarded) = headers
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
    {
        if let Some(first) = forwarded.split(',').next() {
            return first.trim().to_string();
        }
    }

    if let Some(real_ip) = headers.get("X-Real-Ip").and_then(|v| v.to_str().ok()) {
        return real_ip.trim().to_string();
    }

    peer_addr
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|| "unknown".into())
}

pub struct Authenticated(pub AuthUser);

#[async_trait::async_trait]
impl<S> FromRequestParts<S> for Authenticated
where
    S: Send + Sync,
{
    type Rejection = SyntaraError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .map(Authenticated)
            .ok_or_else(|| SyntaraError::Auth("Authentication required".into()))
    }
}
