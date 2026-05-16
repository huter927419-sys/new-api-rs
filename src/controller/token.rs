use axum::{
    Json,
    extract::{Path, State},
};

use crate::common::AppResult;
use crate::dto::{ApiResponse, CreateTokenRequest, DisableTokenResponse, TokenListResponse, TokenView};
use crate::middleware::session_auth::SessionUser;
use crate::model::SharedState;

pub async fn create_token(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Json(req): Json<CreateTokenRequest>,
) -> AppResult<Json<ApiResponse<TokenView>>> {
    let view = crate::service::token::create_token(&state.pool, session.user_id, req).await?;
    Ok(Json(ApiResponse::ok(view)))
}

pub async fn list_tokens(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
) -> AppResult<Json<ApiResponse<TokenListResponse>>> {
    let list = crate::service::token::list_tokens(&state.pool, session.user_id).await?;
    Ok(Json(ApiResponse::ok(list)))
}

pub async fn disable_token(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Path(token_id): Path<i64>,
) -> AppResult<Json<ApiResponse<DisableTokenResponse>>> {
    let disabled =
        crate::service::token::disable_token(&state.pool, session.user_id, token_id).await?;
    if !disabled {
        return Err(crate::common::AppError::NotFound("token not found".into()));
    }
    Ok(Json(ApiResponse::ok(DisableTokenResponse {
        id: token_id,
        disabled: true,
    })))
}
