use std::sync::Arc;

use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};

use crate::common::{AppError, AppResult};
use crate::dto::{ChatCompletionResponse, ChatRequest, ModelListResponse, ModelObject, StreamOptions};
use crate::middleware::token_auth::RelayContext;
use crate::model::{Channel, SharedState};
use crate::relay::{RelayInfo, get_adaptor, stream_usage};
use crate::service::billing;
use crate::service::quota;
use crate::types::RelayFormat;

pub async fn list_models(State(state): State<SharedState>) -> AppResult<Json<ModelListResponse>> {
    let channels = Channel::list_enabled(&state.pool).await.map_err(AppError::Internal)?;
    let mut seen = std::collections::HashSet::new();
    let mut data = Vec::new();

    for ch in channels {
        for model in ch.all_model_ids() {
            if seen.insert(model.clone()) {
                data.push(model_obj(&model, &ch.name));
            }
        }
    }

    if data.is_empty() {
        data.push(model_obj("gpt-4o-mini", "default"));
    }

    Ok(Json(ModelListResponse {
        object: "list".into(),
        data,
    }))
}

fn model_obj(id: &str, owner: &str) -> ModelObject {
    ModelObject {
        id: id.into(),
        object: "model".into(),
        created: chrono::Utc::now().timestamp(),
        owned_by: owner.into(),
    }
}

pub async fn chat_completions(
    State(state): State<SharedState>,
    headers: HeaderMap,
    axum::Extension(relay_ctx): axum::Extension<RelayContext>,
    body: Bytes,
) -> AppResult<Response> {
    let mut req: ChatRequest = crate::common::json::from_slice(&body)?;
    let stream = req.stream.unwrap_or(false);

    if req.model.is_empty() {
        return Err(AppError::msg("model is required"));
    }

    let channel = crate::service::channel_service::select_channel(
        &state.pool,
        &relay_ctx.group,
        &req.model,
    )
    .await?;

    let pre = billing::estimate_pre_consume(&state.pool, &req.model, req.max_tokens)
        .await
        .map_err(AppError::Internal)?;

    let reservation = quota::reserve(&state.pool, &relay_ctx.auth, pre).await?;

    let request_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let ip = headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let settle_ctx = stream_usage::build_settle_context(
        relay_ctx.auth.clone(),
        channel.id,
        req.model.clone(),
        relay_ctx.group.clone(),
        stream,
        ip,
        request_id,
        reservation,
    );

    let info = RelayInfo::new(channel, RelayFormat::OpenAIChat, req.model.clone());
    let adaptor = get_adaptor(info.channel.r#type)
        .ok_or_else(|| AppError::msg("unsupported channel type"))?;

    if stream {
        req.stream = Some(true);
        if adaptor.support_stream_options() {
            req.stream_options = Some(StreamOptions {
                include_usage: Some(true),
            });
        }
        let payload = crate::common::json::to_vec(&req)?;
        let upstream = match adaptor.relay_chat_stream(&info, &payload).await {
            Ok(r) => r,
            Err(e) => {
                let _ = quota::release(&state.pool, &relay_ctx.auth, reservation).await;
                return Err(e);
            }
        };
        let pool = Arc::new(state.pool.clone());
        return Ok(stream_usage::wrap_stream_with_billing(upstream, pool, settle_ctx));
    }

    req.stream = Some(false);
    let payload = crate::common::json::to_vec(&req)?;
    let resp: ChatCompletionResponse = match adaptor.relay_chat(&info, &payload).await {
        Ok(r) => r,
        Err(e) => {
            let _ = quota::release(&state.pool, &relay_ctx.auth, reservation).await;
            return Err(e);
        }
    };

    if let Some(usage) = &resp.usage {
        crate::service::usage::settle_chat_usage(&state.pool, &settle_ctx, usage, Some(&body))
            .await
            .map_err(AppError::Internal)?;
    } else if settle_ctx.reserved_amount() > 0 {
        crate::service::usage::refund_pre_consume(&state.pool, &settle_ctx, "upstream returned no usage")
            .await
            .map_err(AppError::Internal)?;
    }

    Ok((StatusCode::OK, Json(resp)).into_response())
}
