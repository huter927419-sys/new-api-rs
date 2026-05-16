use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, post},
};

use crate::controller::{auth, report, token, usage};
use crate::middleware::session_auth::require_session;
use crate::model::SharedState;

pub fn routes(state: SharedState) -> Router {
    let authed = Router::new()
        .route("/token", post(token::create_token).get(token::list_tokens))
        .route("/token/{id}", delete(token::disable_token))
        .route("/user/usage", get(usage::summary))
        .route("/user/logs", get(usage::logs))
        .route("/user/usage/report", get(report::user_report))
        .route("/admin/usage/by-model", get(report::admin_model_report))
        .route("/admin/usage/by-user", get(report::admin_user_report))
        .layer(from_fn_with_state(state.clone(), require_session))
        .with_state(state.clone());

    Router::new()
        .route("/login", post(auth::login))
        .merge(authed)
        .with_state(state)
}
