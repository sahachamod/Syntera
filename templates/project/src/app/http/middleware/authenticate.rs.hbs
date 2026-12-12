use axum::body::Body;
use axum::http::Request;
use axum::middleware::Next;
use syntara_core::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

pub async fn handle(
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = request
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    match token {
        Some(token) => {
            let jwt_secret = std::env::var("JWT_SECRET")
                .or_else(|_| std::env::var("APP_KEY"))
                .unwrap_or_default();

            match validate_token(token, &jwt_secret) {
                Ok(claims) => {
                    request.extensions_mut().insert(claims);
                    Ok(next.run(request).await)
                }
                Err(_) => Err(StatusCode::UNAUTHORIZED),
            }
        }
        None => Err(StatusCode::UNAUTHORIZED),
    }
}

pub fn generate_token(user_id: &str) -> Result<String, StatusCode> {
    let expiry: u64 = std::env::var("JWT_EXPIRY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600);

    generate_token_with_expiry(user_id, expiry)
}

pub fn generate_refresh_token(user_id: &str) -> Result<String, StatusCode> {
    let expiry: u64 = std::env::var("JWT_REFRESH_EXPIRY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(604800);

    generate_token_with_expiry(user_id, expiry)
}

fn generate_token_with_expiry(user_id: &str, expiry_secs: u64) -> Result<String, StatusCode> {
    use jsonwebtoken::{encode, EncodingKey, Header};

    let jwt_secret = std::env::var("JWT_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        iat: now,
        exp: now + expiry_secs as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn validate_token(token: &str, secret: &str) -> Result<Claims, ()> {
    use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| ())?;

    Ok(token_data.claims)
}
