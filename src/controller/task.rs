use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
};

use crate::common::{AppError, AppResult};
use crate::dto::task::{TaskResponse, VideoCreateRequest};
use crate::middleware::token_auth::RelayContext;
use crate::model::SharedState;

pub async fn create_video(
    State(state): State<SharedState>,
    axum::Extension(relay_ctx): axum::Extension<RelayContext>,
    body: Bytes,
) -> AppResult<(StatusCode, Json<TaskResponse>)> {
    let req: VideoCreateRequest = crate::common::json::from_slice(&body)?;
    if req.model.is_empty() {
        return Err(AppError::msg("model is required"));
    }

    let channel = crate::service::channel_service::select_channel(
        &state.pool,
        &relay_ctx.group,
        &req.model,
    )
    .await?;

    let result = crate::service::task::submit_video_task(
        &state.pool,
        &relay_ctx,
        &channel,
        &req.model,
        &body,
    )
    .await
    .map_err(|e| AppError::msg(e.to_string()))?;

    Ok((
        StatusCode::ACCEPTED,
        Json(TaskResponse {
            id: result.local_task_id,
            object: "video.generation".into(),
            status: result.status,
            model: result.model,
            output: serde_json::from_str(&result.properties).ok(),
        }),
    ))
}

pub async fn fetch_video(
    State(state): State<SharedState>,
    axum::Extension(relay_ctx): axum::Extension<RelayContext>,
    Path(task_id): Path<String>,
) -> AppResult<Json<TaskResponse>> {
    let task = crate::model::Task::find_by_task_id(&state.pool, &task_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::NotFound("task not found".into()))?;

    if task.user_id != relay_ctx.auth.user.id {
        return Err(AppError::Unauthorized("task access denied".into()));
    }

    let task = if task.status == "pending" || task.status == "running" {
        crate::service::task::refresh_task_from_upstream(&state.pool, &task)
            .await
            .unwrap_or(task)
    } else {
        task
    };

    Ok(Json(TaskResponse {
        id: task.task_id,
        object: "video.generation".into(),
        status: task.status,
        model: task.model,
        output: serde_json::from_str(&task.properties).ok(),
    }))
}
