use axum::{Json, extract::{Query, State}};

use crate::common::AppResult;
use crate::dto::ApiResponse;
use crate::middleware::session_auth::SessionUser;
use crate::model::SharedState;

#[derive(Debug, serde::Deserialize)]
pub struct ReportQuery {
    #[serde(default)]
    pub start: i64,
    #[serde(default = "default_end")]
    pub end: i64,
}

fn default_end() -> i64 {
    chrono::Utc::now().timestamp()
}

#[derive(Debug, serde::Deserialize)]
pub struct AdminReportQuery {
    #[serde(default)]
    pub start: i64,
    #[serde(default = "default_end")]
    pub end: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    50
}

pub async fn user_report(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Query(q): Query<ReportQuery>,
) -> AppResult<Json<ApiResponse<crate::service::report::UsageReport>>> {
    let start = if q.start == 0 {
        q.end - 30 * 86400
    } else {
        q.start
    };
    let report = crate::service::report::user_report(
        &state.pool,
        state.db_kind,
        session.user_id,
        start,
        q.end,
    )
    .await
    .map_err(crate::common::AppError::Internal)?;
    Ok(Json(ApiResponse::ok(report)))
}

pub async fn admin_model_report(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Query(q): Query<AdminReportQuery>,
) -> AppResult<Json<ApiResponse<Vec<crate::model::ModelUsageRow>>>> {
    let user = crate::model::User::get_by_id(&state.pool, session.user_id)
        .await
        .map_err(crate::common::AppError::Internal)?
        .ok_or_else(|| crate::common::AppError::Unauthorized("user not found".into()))?;
    if user.role < 10 {
        return Err(crate::common::AppError::Unauthorized("admin only".into()));
    }
    let start = if q.start == 0 {
        q.end - 30 * 86400
    } else {
        q.start
    };
    let rows =
        crate::service::report::admin_model_report(&state.pool, start, q.end, q.limit.min(200))
            .await
            .map_err(crate::common::AppError::Internal)?;
    Ok(Json(ApiResponse::ok(rows)))
}

pub async fn admin_user_report(
    State(state): State<SharedState>,
    axum::Extension(session): axum::Extension<SessionUser>,
    Query(q): Query<AdminReportQuery>,
) -> AppResult<Json<ApiResponse<Vec<crate::model::UserUsageRow>>>> {
    let user = crate::model::User::get_by_id(&state.pool, session.user_id)
        .await
        .map_err(crate::common::AppError::Internal)?
        .ok_or_else(|| crate::common::AppError::Unauthorized("user not found".into()))?;
    if user.role < 10 {
        return Err(crate::common::AppError::Unauthorized("admin only".into()));
    }
    let start = if q.start == 0 {
        q.end - 30 * 86400
    } else {
        q.start
    };
    let rows =
        crate::service::report::admin_user_report(&state.pool, start, q.end, q.limit.min(200))
            .await
            .map_err(crate::common::AppError::Internal)?;
    Ok(Json(ApiResponse::ok(rows)))
}
