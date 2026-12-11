use crate::auth::jwt::JwtManager;
use crate::auth::AuthUser;
use crate::error::SyntaraError;
use axum::body::Body;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::Arc;

pub async fn auth_guard(
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, SyntaraError> {
    let jwt_manager = request
        .extensions()
        .get::<Arc<JwtManager>>()
        .cloned()
        .ok_or_else(|| SyntaraError::Internal("JWT manager not configured".into()))?;

    let token = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| SyntaraError::Auth("Missing authorization header".into()))?;

    let claims = jwt_manager.validate_token(token)?;

    let user = AuthUser {
        id: claims
            .sub
            .parse()
            .map_err(|_| SyntaraError::Auth("Invalid user ID in token".into()))?,
        email: claims.email,
        roles: claims.roles.into_iter().collect(),
        permissions: std::collections::HashSet::new(),
    };

    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

#[derive(Clone)]
pub struct RoleGuard {
    required_roles: Vec<String>,
    require_all: bool,
}

impl RoleGuard {
    pub fn any(roles: Vec<String>) -> Self {
        Self {
            required_roles: roles,
            require_all: false,
        }
    }

    pub fn all(roles: Vec<String>) -> Self {
        Self {
            required_roles: roles,
            require_all: true,
        }
    }

    pub async fn check(
        self,
        request: Request<Body>,
        next: Next,
    ) -> Result<Response, SyntaraError> {
        let user = request
            .extensions()
            .get::<AuthUser>()
            .ok_or_else(|| SyntaraError::Auth("Authentication required".into()))?;

        let authorized = if self.require_all {
            self.required_roles
                .iter()
                .all(|r| user.has_role(r))
        } else {
            self.required_roles
                .iter()
                .any(|r| user.has_role(r))
        };

        if !authorized {
            return Err(SyntaraError::Forbidden("Insufficient role privileges".into()));
        }

        Ok(next.run(request).await)
    }
}

#[derive(Clone)]
pub struct PermissionGuard {
    required_permissions: Vec<String>,
    require_all: bool,
}

impl PermissionGuard {
    pub fn any(permissions: Vec<String>) -> Self {
        Self {
            required_permissions: permissions,
            require_all: false,
        }
    }

    pub fn all(permissions: Vec<String>) -> Self {
        Self {
            required_permissions: permissions,
            require_all: true,
        }
    }

    pub async fn check(
        self,
        request: Request<Body>,
        next: Next,
    ) -> Result<Response, SyntaraError> {
        let user = request
            .extensions()
            .get::<AuthUser>()
            .ok_or_else(|| SyntaraError::Auth("Authentication required".into()))?;

        let authorized = if self.require_all {
            user.has_all_permissions(
                &self
                    .required_permissions
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>(),
            )
        } else {
            self.required_permissions
                .iter()
                .any(|p| user.has_permission(p))
        };

        if !authorized {
            return Err(SyntaraError::Forbidden(
                "Insufficient permissions".into(),
            ));
        }

        Ok(next.run(request).await)
    }
}
