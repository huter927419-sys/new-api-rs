use axum::{Json, Router, routing::get};
use serde_json::{Value, json};

pub fn health_route() -> Router {
    Router::new().route("/api/status", get(health))
}

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": crate::setting::VERSION,
    }))
}
