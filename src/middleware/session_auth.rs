use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::common::AppError;
use crate::model::SharedState;
use crate::service::auth::{self, SessionClaims};

#[derive(Debug, Clone)]
pub struct SessionUser {
    pub user_id: i64,
    pub username: String,
}

pub async fn require_session(
    State(state): State<SharedState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let token = auth_header
        .strip_prefix("Bearer ")
        .or_else(|| auth_header.strip_prefix("bearer "))
        .ok_or_else(|| AppError::Unauthorized("missing session token".into()))?
        .trim();

    let claims: SessionClaims = auth::verify_session_token(token)?;
    let user = crate::model::User::get_by_id(&state.pool, claims.sub)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized("user not found".into()))?;

    req.extensions_mut().insert(SessionUser {
        user_id: user.id,
        username: user.username,
    });
    Ok(next.run(req).await)
}
