use axum::body::Body;
use axum::http::{Request, Method, header};
use axum::middleware::Next;
use axum::response::IntoResponse;
use syntara_core::prelude::*;

pub async fn handle(
    request: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    let is_safe = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );

    if is_safe {
        let mut response = next.run(request).await;
        attach_csrf_cookie(&mut response);
        return Ok(response);
    }

    let csrf_secret = std::env::var("CSRF_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_default();

    let cookie_token = request
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|cookies| extract_csrf_cookie(cookies));

    let header_token = request
        .headers()
        .get("X-CSRF-TOKEN")
        .or_else(|| request.headers().get("X-XSRF-TOKEN"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    match (cookie_token, header_token) {
        (Some(cookie), Some(header)) => {
            if verify_csrf_token(&cookie, &header, &csrf_secret) {
                let mut response = next.run(request).await;
                attach_csrf_cookie(&mut response);
                Ok(response)
            } else {
                Err(StatusCode::FORBIDDEN)
            }
        }
        _ => Err(StatusCode::FORBIDDEN),
    }
}

pub fn generate_csrf_token() -> (String, String) {
    use rand::Rng;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use base64::Engine;

    let csrf_secret = std::env::var("CSRF_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_default();

    let mut rng = rand::thread_rng();
    let nonce: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
    let nonce_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&nonce);

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let message = format!("{}.{}", nonce_b64, timestamp);

    let mut mac = Hmac::<Sha256>::new_from_slice(csrf_secret.as_bytes()).unwrap();
    mac.update(message.as_bytes());
    let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    let token = format!("{}.{}", message, signature);
    let cookie_value = token.clone();

    (token, cookie_value)
}

fn verify_csrf_token(cookie_token: &str, header_token: &str, secret: &str) -> bool {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use base64::Engine;

    if cookie_token != header_token {
        return false;
    }

    let parts: Vec<&str> = cookie_token.rsplitn(2, '.').collect();
    if parts.len() != 2 {
        return false;
    }

    let (signature, message) = (parts[0], parts[1]);

    let mut mac = match Hmac::<Sha256>::new_from_slice(secret.as_bytes()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(message.as_bytes());
    let expected = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    if signature != expected {
        return false;
    }

    let msg_parts: Vec<&str> = message.splitn(2, '.').collect();
    if msg_parts.len() != 2 {
        return false;
    }

    let timestamp: u64 = match msg_parts[1].parse() {
        Ok(t) => t,
        Err(_) => return false,
    };

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let expiry: u64 = std::env::var("CSRF_TOKEN_EXPIRY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600);

    now - timestamp < expiry
}

fn extract_csrf_cookie(cookies: &str) -> Option<String> {
    cookies
        .split(';')
        .map(|s| s.trim())
        .find(|s| s.starts_with("XSRF-TOKEN="))
        .map(|s| s.trim_start_matches("XSRF-TOKEN=").to_string())
}

fn attach_csrf_cookie(response: &mut Response) {
    let (token, _) = generate_csrf_token();
    let cookie = format!(
        "XSRF-TOKEN={}; Path=/; SameSite=lax",
        token
    );
    if let Ok(val) = cookie.parse() {
        response.headers_mut().append(header::SET_COOKIE, val);
    }
}
