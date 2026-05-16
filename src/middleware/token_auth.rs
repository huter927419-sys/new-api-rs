use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::common::AppError;
use crate::model::SharedState;
use crate::service::auth::AuthContext;

#[derive(Clone)]
pub struct RelayContext {
    pub auth: AuthContext,
    pub group: String,
}

pub async fn token_auth(
    State(state): State<SharedState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let key = auth_header
        .strip_prefix("Bearer ")
        .or_else(|| auth_header.strip_prefix("bearer "))
        .unwrap_or(auth_header)
        .trim();

    let auth = crate::service::auth::authenticate_api_key(&state.pool, key).await?;

    let group = if auth.token.group_name.is_empty() {
        auth.user.group_name.clone()
    } else {
        auth.token.group_name.clone()
    };

    req.extensions_mut().insert(RelayContext { auth, group });
    Ok(next.run(req).await)
}
