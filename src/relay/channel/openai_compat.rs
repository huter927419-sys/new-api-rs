use async_trait::async_trait;
use axum::body::Body;
use axum::response::Response;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};

use crate::common::{AppError, AppResult};
use crate::constant::channel::ChannelType;
use crate::dto::ChatCompletionResponse;
use crate::relay::RelayInfo;
use crate::relay::channel::Adaptor;

pub struct OpenAiCompatAdaptor {
    pub channel_type: ChannelType,
}

impl OpenAiCompatAdaptor {
    pub fn new(channel_type: ChannelType) -> Self {
        Self { channel_type }
    }

    fn resolve_base_url(info: &RelayInfo) -> String {
        if !info.channel.base_url.is_empty() {
            info.channel.base_url.trim_end_matches('/').to_string()
        } else if let Some(default) = ChannelType::from_i32(info.channel.r#type)
            .and_then(|t| t.default_base_url())
        {
            default.trim_end_matches('/').to_string()
        } else {
            "https://api.openai.com".to_string()
        }
    }

    fn chat_url(info: &RelayInfo) -> String {
        format!("{}/v1/chat/completions", Self::resolve_base_url(info))
    }

    fn auth_header(info: &RelayInfo) -> (String, String) {
        match ChannelType::from_i32(info.channel.r#type) {
            Some(ChannelType::Ali) => (
                "Authorization".into(),
                format!("Bearer {}", info.api_key()),
            ),
            _ => (
                AUTHORIZATION.to_string(),
                format!("Bearer {}", info.api_key()),
            ),
        }
    }
}

#[async_trait]
impl Adaptor for OpenAiCompatAdaptor {
    fn name(&self) -> &'static str {
        "openai_compat"
    }

    fn support_stream_options(&self) -> bool {
        self.channel_type.is_openai_compatible()
    }

    async fn relay_chat(&self, info: &RelayInfo, body: &[u8]) -> AppResult<ChatCompletionResponse> {
        let url = Self::chat_url(info);
        let (header_name, header_value) = Self::auth_header(info);
        let client = reqwest::Client::new();

        let resp = client
            .post(&url)
            .header(header_name, header_value)
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_vec())
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        let status = resp.status();
        let bytes = resp.bytes().await.map_err(|e| AppError::Upstream(e.to_string()))?;

        if !status.is_success() {
            return Err(AppError::Upstream(String::from_utf8_lossy(&bytes).into()));
        }

        crate::common::json::from_slice(&bytes)
    }

    async fn relay_chat_stream(&self, info: &RelayInfo, body: &[u8]) -> AppResult<Response<Body>> {
        let url = Self::chat_url(info);
        let (header_name, header_value) = Self::auth_header(info);
        let client = reqwest::Client::new();

        let resp = client
            .post(&url)
            .header(header_name, header_value)
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_vec())
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        let status = resp.status();
        if !status.is_success() {
            let err = resp.text().await.unwrap_or_default();
            return Err(AppError::Upstream(err));
        }

        let stream = resp.bytes_stream();
        let body = Body::from_stream(stream);

        Ok(Response::builder()
            .status(status)
            .header("Content-Type", "text/event-stream")
            .header("Cache-Control", "no-cache")
            .body(body)
            .unwrap())
    }
}
