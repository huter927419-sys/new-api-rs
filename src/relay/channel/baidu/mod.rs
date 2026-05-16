use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use futures::StreamExt;
use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use tokio_stream::wrappers::ReceiverStream;

use crate::common::{AppError, AppResult};
use crate::dto::{
    ChatCompletionResponse, ChatMessage, ChatRequest, ChatStreamChoice, ChatStreamChunk,
    ChatStreamDelta, Usage,
};
use crate::relay::RelayInfo;
use crate::relay::channel::Adaptor;
use crate::relay::sse::{format_sse_data, sse_done, sse_response};

static TOKEN_CACHE: OnceLock<RwLock<HashMap<String, CachedToken>>> = OnceLock::new();

#[derive(Clone)]
struct CachedToken {
    token: String,
    expires_at: Instant,
}

#[derive(Debug, Serialize)]
struct BaiduChatRequest {
    messages: Vec<BaiduMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
struct BaiduMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct BaiduChatResponse {
    id: String,
    created: i64,
    result: String,
    usage: Usage,
    #[serde(default)]
    error_msg: String,
}

#[derive(Debug, Deserialize)]
struct BaiduChatStreamResponse {
    id: String,
    created: i64,
    result: String,
    is_end: bool,
    usage: Usage,
    #[serde(default)]
    error_msg: String,
}

pub struct BaiduAdaptor;

fn endpoint_suffix(model: &str) -> String {
    match model {
        "ERNIE-4.0" | "ERNIE-Bot-4" | "ERNIE-4.0-8K" => "completions_pro".into(),
        "ERNIE-Bot" | "ERNIE-3.5-8K" => "completions".into(),
        "ERNIE-Bot-turbo" | "ERNIE-Lite-8K-0922" => "eb-instant".into(),
        "ERNIE-Speed" | "ERNIE-Speed-8K" => "ernie_speed".into(),
        other => other.to_lowercase().replace('-', "_"),
    }
}

async fn access_token(api_key: &str) -> AppResult<String> {
    let cache = TOKEN_CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(guard) = cache.read() {
        if let Some(c) = guard.get(api_key) {
            if c.expires_at > Instant::now() {
                return Ok(c.token.clone());
            }
        }
    }

    let parts: Vec<&str> = api_key.split('|').collect();
    if parts.len() != 2 {
        return Err(AppError::msg("invalid baidu api key, expected api_key|secret_key"));
    }

    let url = format!(
        "https://aip.baidubce.com/oauth/2.0/token?grant_type=client_credentials&client_id={}&client_secret={}",
        parts[0], parts[1]
    );
    let client = reqwest::Client::new();
    #[derive(Deserialize)]
    struct TokenResp {
        access_token: String,
        expires_in: u64,
    }
    let resp: TokenResp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?
        .json()
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?;

    if let Ok(mut guard) = cache.write() {
        guard.insert(
            api_key.to_string(),
            CachedToken {
                token: resp.access_token.clone(),
                expires_at: Instant::now() + Duration::from_secs(resp.expires_in.saturating_sub(60)),
            },
        );
    }
    Ok(resp.access_token)
}

fn convert_request(req: &ChatRequest, stream: bool) -> BaiduChatRequest {
    let mut system = None;
    let mut messages = Vec::new();
    for m in &req.messages {
        let content = message_content(m);
        if m.role == "system" {
            system = Some(content);
        } else {
            messages.push(BaiduMessage {
                role: m.role.clone(),
                content,
            });
        }
    }
    BaiduChatRequest {
        messages,
        system,
        temperature: req.temperature,
        stream: if stream { Some(true) } else { None },
    }
}

fn message_content(m: &ChatMessage) -> String {
    match &m.content {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
        None => String::new(),
    }
}

async fn chat_url(info: &RelayInfo) -> AppResult<String> {
    let base = if info.channel.base_url.is_empty() {
        "https://aip.baidubce.com"
    } else {
        info.channel.base_url.trim_end_matches('/')
    };
    let suffix = endpoint_suffix(&info.model);
    let token = access_token(info.api_key()).await?;
    Ok(format!(
        "{base}/rpc/2.0/ai_custom/v1/wenxinworkshop/chat/{suffix}?access_token={token}"
    ))
}

fn normalize_baidu_usage(usage: &Usage) -> Usage {
    if usage.total_tokens > 0 && usage.completion_tokens == 0 && usage.prompt_tokens > 0 {
        return Usage {
            completion_tokens: usage.total_tokens.saturating_sub(usage.prompt_tokens),
            ..*usage
        };
    }
    *usage
}

fn baidu_to_openai_chunk(
    baidu: &BaiduChatStreamResponse,
    model: &str,
    usage: Option<Usage>,
) -> ChatStreamChunk {
    ChatStreamChunk {
        id: Some(baidu.id.clone()),
        object: "chat.completion.chunk".into(),
        created: baidu.created,
        model: model.to_string(),
        choices: vec![ChatStreamChoice {
            index: 0,
            delta: ChatStreamDelta {
                role: None,
                content: if baidu.result.is_empty() {
                    None
                } else {
                    Some(baidu.result.clone())
                },
            },
            finish_reason: if baidu.is_end { Some("stop".into()) } else { None },
        }],
        usage,
    }
}

fn parse_stream_line(line: &str) -> Option<BaiduChatStreamResponse> {
    let payload = line
        .trim()
        .strip_prefix("data:")
        .map(str::trim)
        .unwrap_or(line.trim());
    if payload.is_empty() || payload == "[DONE]" {
        return None;
    }
    serde_json::from_str(payload).ok()
}

#[async_trait]
impl Adaptor for BaiduAdaptor {
    fn name(&self) -> &'static str {
        "baidu"
    }

    async fn relay_chat(&self, info: &RelayInfo, body: &[u8]) -> AppResult<ChatCompletionResponse> {
        let req: ChatRequest = crate::common::json::from_slice(body)?;
        let url = chat_url(info).await?;
        let payload = convert_request(&req, false);
        let client = reqwest::Client::new();
        let baidu: BaiduChatResponse = client
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?
            .json()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        if !baidu.error_msg.is_empty() {
            return Err(AppError::Upstream(baidu.error_msg));
        }

        Ok(ChatCompletionResponse {
            id: baidu.id,
            object: "chat.completion".into(),
            created: baidu.created,
            model: info.model.clone(),
            choices: vec![crate::dto::ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".into(),
                    content: Some(serde_json::Value::String(baidu.result)),
                    name: None,
                },
                finish_reason: Some("stop".into()),
            }],
            usage: Some(normalize_baidu_usage(&baidu.usage)),
        })
    }

    async fn relay_chat_stream(&self, info: &RelayInfo, body: &[u8]) -> AppResult<Response<Body>> {
        let req: ChatRequest = crate::common::json::from_slice(body)?;
        let url = chat_url(info).await?;
        let payload = convert_request(&req, true);
        let model = info.model.clone();

        let client = reqwest::Client::new();
        let resp = client
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        if !resp.status().is_success() {
            let err = resp.text().await.unwrap_or_default();
            return Err(AppError::Upstream(err));
        }

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, Infallible>>(32);
        let mut upstream = resp.bytes_stream();

        tokio::spawn(async move {
            let mut buf = Vec::new();
            let mut last_usage = Usage::default();

            while let Some(item) = upstream.next().await {
                let chunk = match item {
                    Ok(c) => c,
                    Err(_) => break,
                };
                buf.extend_from_slice(&chunk);

                while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
                    let line_bytes: Vec<u8> = buf.drain(..=pos).collect();
                    let line = String::from_utf8_lossy(&line_bytes);
                    let Some(baidu) = parse_stream_line(&line) else {
                        continue;
                    };
                    if !baidu.error_msg.is_empty() {
                        break;
                    }
                    if baidu.usage.total_tokens > 0 {
                        last_usage = normalize_baidu_usage(&baidu.usage);
                    }
                    let usage = if baidu.is_end && last_usage.total_tokens > 0 {
                        Some(last_usage.clone())
                    } else {
                        None
                    };
                    let chunk = baidu_to_openai_chunk(&baidu, &model, usage);
                    if tx.send(Ok(format_sse_data(&chunk))).await.is_err() {
                        return;
                    }
                    if baidu.is_end {
                        let _ = tx.send(Ok(sse_done())).await;
                        return;
                    }
                }
            }

            if last_usage.total_tokens > 0 {
                let tail = ChatStreamChunk {
                    id: None,
                    object: "chat.completion.chunk".into(),
                    created: chrono::Utc::now().timestamp(),
                    model: model.clone(),
                    choices: vec![],
                    usage: Some(last_usage),
                };
                let _ = tx.send(Ok(format_sse_data(&tail))).await;
            }
            let _ = tx.send(Ok(sse_done())).await;
        });

        Ok(sse_response(Body::from_stream(ReceiverStream::new(rx))))
    }
}
