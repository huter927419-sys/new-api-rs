use axum::{Json, extract::{Query, State}};

use crate::common::AppResult;
use crate::dto::ApiResponse;
use crate::middleware::session_auth::SessionUser;
use crate::model::{ConsumeLog, SharedState};

#[derive(Debug, serde::Deserialize)]
pub struct UsageQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
}

pub async fn summary(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
) -> AppResult<Json<ApiResponse<crate::service::usage::UserUsageSummary>>> {
    let summary = crate::service::usage::user_usage_summary(&state.pool, session.user_id).await
        .map_err(crate::common::AppError::Internal)?;
    Ok(Json(ApiResponse::ok(summary)))
}

pub async fn logs(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Query(q): Query<UsageQuery>,
) -> AppResult<Json<ApiResponse<Vec<ConsumeLog>>>> {
    let logs = ConsumeLog::list_by_user(&state.pool, session.user_id, q.limit.min(100), q.offset)
        .await
        .map_err(crate::common::AppError::Internal)?;
    Ok(Json(ApiResponse::ok(logs)))
}
