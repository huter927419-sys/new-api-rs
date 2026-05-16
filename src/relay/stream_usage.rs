use std::convert::Infallible;
use std::sync::Arc;
use axum::body::{Body, Bytes};
use axum::response::Response;
use futures::StreamExt;
use tokio_stream::wrappers::ReceiverStream;

use crate::dto::Usage;
use crate::model::DbPool;
use crate::service::usage::{SettleContext, settle_chat_usage};

pub fn wrap_stream_with_billing(
    upstream: Response<Body>,
    pool: Arc<DbPool>,
    ctx: SettleContext,
) -> Response<Body> {
    let (parts, body) = upstream.into_parts();
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, Infallible>>(32);

    tokio::spawn(async move {
        let mut last_usage: Option<Usage> = None;
        let mut stream = body.into_data_stream();

        while let Some(item) = stream.next().await {
            match item {
                Ok(bytes) => {
                    if let Some(u) = parse_usage_from_sse(&bytes) {
                        last_usage = Some(u);
                    }
                    if tx.send(Ok(bytes)).await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }

        if let Some(usage) = last_usage {
            let _ = settle_chat_usage(&pool, &ctx, &usage, None).await;
        } else if ctx.reserved_amount() > 0 {
            let _ = crate::service::usage::refund_pre_consume(
                &pool,
                &ctx,
                "stream ended without usage",
            )
            .await;
        }
    });

    let out_body = Body::from_stream(ReceiverStream::new(rx));
    Response::from_parts(parts, out_body)
}

pub fn parse_usage_from_sse(chunk: &[u8]) -> Option<Usage> {
    let text = String::from_utf8_lossy(chunk);
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("data:") {
            continue;
        }
        let payload = line.trim_start_matches("data:").trim();
        if payload.is_empty() || payload == "[DONE]" {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(payload) {
            if let Some(usage_val) = v.get("usage") {
                if let Ok(u) = serde_json::from_value::<Usage>(usage_val.clone()) {
                    if u.total_tokens > 0 || u.prompt_tokens > 0 || u.completion_tokens > 0 {
                        return Some(u);
                    }
                }
            }
        }
    }
    None
}

pub fn build_settle_context(
    auth: crate::service::auth::AuthContext,
    channel_id: i64,
    model: String,
    group: String,
    is_stream: bool,
    ip: String,
    request_id: String,
    reservation: crate::service::quota::QuotaReservation,
) -> SettleContext {
    SettleContext::from_reservation(
        auth,
        channel_id,
        model,
        group,
        is_stream,
        ip,
        request_id,
        reservation,
    )
}
