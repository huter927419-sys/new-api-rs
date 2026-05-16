use axum::{
    Router,
    routing::{get, post},
};
use axum::middleware::from_fn_with_state;

use crate::controller::relay::{chat_completions, list_models};
use crate::middleware::rate_limit::relay_rate_limit;
use crate::middleware::token_auth::token_auth;
use crate::model::SharedState;

pub fn routes(state: SharedState) -> Router {
    Router::new()
        .route("/v1/models", get(list_models))
        .route("/v1/chat/completions", post(chat_completions))
        .with_state(state.clone())
        .layer(from_fn_with_state(state.clone(), relay_rate_limit))
        .layer(from_fn_with_state(state, token_auth))
}
