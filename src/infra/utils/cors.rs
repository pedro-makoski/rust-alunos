use axum::http::{HeaderValue, Method};
use tower_http::cors::{AllowHeaders, CorsLayer};

pub fn build_cors_layer() -> CorsLayer {
    let origin = HeaderValue::from_static("http://localhost:3000");

    CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(AllowHeaders::mirror_request())
        .allow_credentials(true)
}
