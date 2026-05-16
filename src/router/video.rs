use axum::{
    Router,
    routing::{get, post},
};
use axum::middleware::from_fn_with_state;

use crate::controller::task::{create_video, fetch_video};
use crate::middleware::rate_limit::relay_rate_limit;
use crate::middleware::token_auth::token_auth;
use crate::model::SharedState;

pub fn routes(state: SharedState) -> Router {
    Router::new()
        .route("/v1/videos", post(create_video))
        .route("/v1/videos/{task_id}", get(fetch_video))
        .route("/v1/video/generations", post(create_video))
        .route("/v1/video/generations/{task_id}", get(fetch_video))
        .with_state(state.clone())
        .layer(from_fn_with_state(state.clone(), relay_rate_limit))
        .layer(from_fn_with_state(state, token_auth))
}
