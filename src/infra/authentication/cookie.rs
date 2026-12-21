use axum::http::{HeaderMap, header::COOKIE};
use cookie::{Cookie, time::Duration};

pub const JWT_COOKIE_NAME: &str = "jwt-login";

pub fn build_auth_cookie(token: &str) -> String {
    Cookie::build((JWT_COOKIE_NAME, token.to_string()))
        .http_only(true)
        .path("/")
        .max_age(Duration::days(7))
        .build()
        .to_string()
}

pub fn build_logout_cookie() -> String {
    Cookie::build((JWT_COOKIE_NAME, String::new()))
        .http_only(true)
        .path("/")
        .max_age(Duration::seconds(0))
        .build()
        .to_string()
}

pub fn extract_jwt_cookie(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(COOKIE)?.to_str().ok()?;

    for pair in cookie_header.split(';') {
        if let Ok(parsed) = Cookie::parse(pair.trim()) {
            if parsed.name() == JWT_COOKIE_NAME {
                let value = parsed.value().trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }

    None
}
