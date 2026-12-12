use axum::body::Body;
use axum::http::{Request, header};
use axum::middleware::Next;
use axum::response::IntoResponse;
use syntara_core::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionData {
    pub id: String,
    pub user_id: Option<String>,
    pub created_at: u64,
    pub expires_at: u64,
    pub data: std::collections::HashMap<String, String>,
}

impl SessionData {
    pub fn new(lifetime_secs: u64) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            id: generate_session_id(),
            user_id: None,
            created_at: now,
            expires_at: now + lifetime_secs,
            data: std::collections::HashMap::new(),
        }
    }

    pub fn is_expired(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        now >= self.expires_at
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn remove(&mut self, key: &str) {
        self.data.remove(key);
    }
}

pub async fn handle(
    mut request: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    let session_secret = std::env::var("SESSION_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_default();

    let lifetime: u64 = std::env::var("SESSION_LIFETIME")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(120)
        * 60;

    let session = request
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|cookies| extract_session_cookie(cookies))
        .and_then(|token| decode_session(&token, &session_secret))
        .filter(|s| !s.is_expired())
        .unwrap_or_else(|| SessionData::new(lifetime));

    request.extensions_mut().insert(session.clone());
    let mut response = next.run(request).await;

    let secure = std::env::var("SESSION_SECURE")
        .map(|v| v == "true")
        .unwrap_or(true);
    let http_only = std::env::var("SESSION_HTTP_ONLY")
        .map(|v| v == "true")
        .unwrap_or(true);
    let same_site = std::env::var("SESSION_SAME_SITE")
        .unwrap_or_else(|_| "lax".into());

    let encoded = encode_session(&session, &session_secret);
    let cookie = format!(
        "syntara_session={}; Path=/; Max-Age={}; SameSite={}{}{}",
        encoded,
        lifetime,
        same_site,
        if secure { "; Secure" } else { "" },
        if http_only { "; HttpOnly" } else { "" },
    );

    response.headers_mut().insert(
        header::SET_COOKIE,
        cookie.parse().unwrap(),
    );

    Ok(response)
}

fn extract_session_cookie(cookies: &str) -> Option<String> {
    cookies
        .split(';')
        .map(|s| s.trim())
        .find(|s| s.starts_with("syntara_session="))
        .map(|s| s.trim_start_matches("syntara_session=").to_string())
}

fn encode_session(session: &SessionData, secret: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use base64::Engine;

    let json = serde_json::to_string(session).unwrap_or_default();
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json.as_bytes());

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(payload.as_bytes());
    let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    format!("{}.{}", payload, signature)
}

fn decode_session(token: &str, secret: &str) -> Option<SessionData> {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use base64::Engine;

    let parts: Vec<&str> = token.splitn(2, '.').collect();
    if parts.len() != 2 {
        return None;
    }

    let (payload, signature) = (parts[0], parts[1]);

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(payload.as_bytes());
    let expected = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    if signature != expected {
        return None;
    }

    let json_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).ok()?;
    serde_json::from_slice(&json_bytes).ok()
}

fn generate_session_id() -> String {
    use rand::Rng;
    use base64::Engine;
    let mut rng = rand::thread_rng();
    let bytes: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&bytes)
}
