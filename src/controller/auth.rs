use axum::{Json, extract::State};

use crate::common::AppResult;
use crate::dto::{ApiResponse, auth::{LoginRequest, LoginResponse}};
use crate::model::SharedState;

pub async fn login(
    State(state): State<SharedState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<ApiResponse<LoginResponse>>> {
    let token = crate::service::auth::login(&state.pool, &req.username, &req.password).await?;
    let user = crate::model::User::get_by_username(&state.pool, &req.username)
        .await
        .map_err(crate::common::AppError::Internal)?
        .ok_or_else(|| crate::common::AppError::msg("user missing"))?;

    Ok(Json(ApiResponse::ok(LoginResponse {
        token,
        username: user.username,
        user_id: user.id,
    })))
}
