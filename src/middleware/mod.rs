pub mod rate_limit;
pub mod session_auth;
pub mod token_auth;

use axum::http::{HeaderValue, Method, header};
use tower_http::cors::{Any, CorsLayer};

pub fn cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .expose_headers([header::CONTENT_TYPE])
}

pub fn request_id() -> HeaderValue {
    HeaderValue::from_str(&format!("req-{}", uuid::Uuid::new_v4().simple())).unwrap()
}
