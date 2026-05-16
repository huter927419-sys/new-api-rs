use std::convert::Infallible;

use async_trait::async_trait;
use axum::body::Body;
use axum::response::Response;
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use bytes::Bytes;
use futures::{SinkExt, StreamExt};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tokio_stream::wrappers::ReceiverStream;
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::common::{AppError, AppResult};
use crate::dto::{
    ChatCompletionResponse, ChatMessage, ChatRequest, ChatStreamChoice, ChatStreamChunk,
    ChatStreamDelta, Usage,
};
use crate::relay::RelayInfo;
use crate::relay::channel::Adaptor;
use crate::relay::sse::{format_sse_data, sse_done, sse_response};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Serialize)]
struct XunfeiRequest {
    header: XunfeiHeader,
    parameter: XunfeiParameter,
    payload: XunfeiPayload,
}

#[derive(Debug, Serialize)]
struct XunfeiHeader {
    app_id: String,
}

#[derive(Debug, Serialize)]
struct XunfeiParameter {
    chat: XunfeiChatParam,
}

#[derive(Debug, Serialize)]
struct XunfeiChatParam {
    domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    max_tokens: u32,
}

#[derive(Debug, Serialize)]
struct XunfeiPayload {
    message: XunfeiPayloadMessage,
}

#[derive(Debug, Serialize)]
struct XunfeiPayloadMessage {
    text: Vec<XunfeiMsg>,
}

#[derive(Debug, Serialize, Deserialize)]
struct XunfeiMsg {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct XunfeiResponse {
    payload: XunfeiResponsePayload,
}

#[derive(Debug, Deserialize)]
struct XunfeiResponsePayload {
    choices: XunfeiChoices,
    usage: Option<XunfeiUsageWrap>,
}

#[derive(Debug, Deserialize)]
struct XunfeiChoices {
    status: i32,
    text: Vec<XunfeiMsg>,
}

#[derive(Debug, Deserialize)]
struct XunfeiUsageWrap {
    text: Usage,
}

pub struct XunfeiAdaptor;

fn parse_key(api_key: &str) -> AppResult<(String, String, String)> {
    let parts: Vec<&str> = api_key.split('|').collect();
    if parts.len() != 3 {
        return Err(AppError::msg(
            "invalid xunfei api key, expected app_id|api_key|api_secret",
        ));
    }
    Ok((parts[0].into(), parts[1].into(), parts[2].into()))
}

fn api_version(model: &str) -> &str {
    if let Some(v) = model.strip_prefix("SparkDesk-") {
        v
    } else {
        "v3.5"
    }
}

fn spark_domain(version: &str) -> &'static str {
    match version {
        "v1.1" => "lite",
        "v2.1" => "generalv2",
        "v3.1" => "generalv3",
        "v3.5" => "generalv3.5",
        "v4.0" => "4.0Ultra",
        _ => "generalv3.5",
    }
}

fn build_auth_url(api_key: &str, api_secret: &str, version: &str) -> AppResult<String> {
    let host = "spark-api.xf-yun.com";
    let path = format!("/{version}/chat");
    let date = chrono::Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
    let sign_raw = format!("host: {host}\ndate: {date}\nGET {path} HTTP/1.1");
    let mut mac = HmacSha256::new_from_slice(api_secret.as_bytes())
        .map_err(|e| AppError::msg(e.to_string()))?;
    mac.update(sign_raw.as_bytes());
    let signature = B64.encode(mac.finalize().into_bytes());
    let auth = format!(
        "hmac username=\"{api_key}\", algorithm=\"hmac-sha256\", headers=\"host date request-line\", signature=\"{signature}\""
    );
    let authorization = B64.encode(auth.as_bytes());
    Ok(format!(
        "wss://{host}{path}?authorization={authorization}&date={date}&host={host}"
    ))
}

fn convert_request(req: &ChatRequest, app_id: &str, domain: &str) -> XunfeiRequest {
    let mut text = Vec::new();
    for m in &req.messages {
        text.push(XunfeiMsg {
            role: m.role.clone(),
            content: match &m.content {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
                None => String::new(),
            },
        });
    }
    XunfeiRequest {
        header: XunfeiHeader {
            app_id: app_id.to_string(),
        },
        parameter: XunfeiParameter {
            chat: XunfeiChatParam {
                domain: domain.to_string(),
                temperature: req.temperature,
                max_tokens: req.max_tokens.unwrap_or(4096),
            },
        },
        payload: XunfeiPayload {
            message: XunfeiPayloadMessage { text },
        },
    }
}

fn xunfei_to_openai_chunk(
    resp: &XunfeiResponse,
    model: &str,
    usage: Option<Usage>,
) -> ChatStreamChunk {
    let content = resp
        .payload
        .choices
        .text
        .first()
        .map(|t| t.content.clone())
        .unwrap_or_default();
    ChatStreamChunk {
        id: None,
        object: "chat.completion.chunk".into(),
        created: chrono::Utc::now().timestamp(),
        model: model.to_string(),
        choices: vec![ChatStreamChoice {
            index: 0,
            delta: ChatStreamDelta {
                role: None,
                content: if content.is_empty() {
                    None
                } else {
                    Some(content)
                },
            },
            finish_reason: if resp.payload.choices.status == 2 {
                Some("stop".into())
            } else {
                None
            },
        }],
        usage,
    }
}

async fn xunfei_call(info: &RelayInfo, body: &[u8]) -> AppResult<(String, Usage)> {
    let req: ChatRequest = crate::common::json::from_slice(body)?;
    let (app_id, api_key, api_secret) = parse_key(info.api_key())?;
    let version = api_version(&info.model);
    let domain = spark_domain(version);
    let url = build_auth_url(&api_key, &api_secret, version)?;
    let payload = convert_request(&req, &app_id, domain);

    let (ws, _) = connect_async(&url)
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?;
    let (mut write, mut read) = ws.split();
    let msg = serde_json::to_string(&payload).map_err(|e| AppError::msg(e.to_string()))?;
    write
        .send(Message::Text(msg.into()))
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?;

    let mut content = String::new();
    let mut usage = Usage::default();
    while let Some(frame) = read.next().await {
        let frame = frame.map_err(|e| AppError::Upstream(e.to_string()))?;
        if let Message::Text(text) = frame {
            let resp: XunfeiResponse = serde_json::from_str(&text)
                .map_err(|e| AppError::Upstream(format!("xunfei parse: {e}")))?;
            if let Some(t) = resp.payload.choices.text.first() {
                content.push_str(&t.content);
            }
            if let Some(u) = resp.payload.usage {
                usage.prompt_tokens = usage.prompt_tokens.saturating_add(u.text.prompt_tokens);
                usage.completion_tokens =
                    usage.completion_tokens.saturating_add(u.text.completion_tokens);
                usage.total_tokens = usage.total_tokens.saturating_add(u.text.total_tokens);
            }
            if resp.payload.choices.status == 2 {
                break;
            }
        }
    }
    Ok((content, usage))
}

#[async_trait]
impl Adaptor for XunfeiAdaptor {
    fn name(&self) -> &'static str {
        "xunfei"
    }

    async fn relay_chat(&self, info: &RelayInfo, body: &[u8]) -> AppResult<ChatCompletionResponse> {
        let (content, usage) = xunfei_call(info, body).await?;
        Ok(ChatCompletionResponse {
            id: format!("xunfei-{}", uuid::Uuid::new_v4().simple()),
            object: "chat.completion".into(),
            created: chrono::Utc::now().timestamp(),
            model: info.model.clone(),
            choices: vec![crate::dto::ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".into(),
                    content: Some(serde_json::Value::String(content)),
                    name: None,
                },
                finish_reason: Some("stop".into()),
            }],
            usage: Some(usage),
        })
    }

    async fn relay_chat_stream(&self, info: &RelayInfo, body: &[u8]) -> AppResult<Response<Body>> {
        let req: ChatRequest = crate::common::json::from_slice(body)?;
        let (app_id, api_key, api_secret) = parse_key(info.api_key())?;
        let version = api_version(&info.model);
        let domain = spark_domain(version);
        let url = build_auth_url(&api_key, &api_secret, version)?;
        let payload = convert_request(&req, &app_id, domain);
        let model = info.model.clone();

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, Infallible>>(32);

        tokio::spawn(async move {
            let ws = connect_async(&url).await;
            let Ok((ws, _)) = ws else {
                return;
            };
            let (mut write, mut read) = ws.split();
            let msg = match serde_json::to_string(&payload) {
                Ok(m) => m,
                Err(_) => return,
            };
            if write.send(Message::Text(msg.into())).await.is_err() {
                return;
            }

            let mut usage = Usage::default();
            while let Some(frame) = read.next().await {
                let Ok(frame) = frame else { break };
                let Message::Text(text) = frame else { continue };
                let Ok(resp) = serde_json::from_str::<XunfeiResponse>(&text) else {
                    continue;
                };
                if let Some(ref u) = resp.payload.usage {
                    usage.prompt_tokens = usage.prompt_tokens.saturating_add(u.text.prompt_tokens);
                    usage.completion_tokens =
                        usage.completion_tokens.saturating_add(u.text.completion_tokens);
                    usage.total_tokens = usage.total_tokens.saturating_add(u.text.total_tokens);
                }
                let done = resp.payload.choices.status == 2;
                let chunk_usage = if done && usage.total_tokens > 0 {
                    Some(usage.clone())
                } else {
                    None
                };
                if tx
                    .send(Ok(format_sse_data(&xunfei_to_openai_chunk(
                        &resp, &model, chunk_usage,
                    ))))
                    .await
                    .is_err()
                {
                    return;
                }
                if done {
                    break;
                }
            }
            let _ = tx.send(Ok(sse_done())).await;
        });

        Ok(sse_response(Body::from_stream(ReceiverStream::new(rx))))
    }
}
