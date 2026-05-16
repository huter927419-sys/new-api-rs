pub mod baidu;
pub mod openai;
pub mod openai_compat;
pub mod task;
pub mod xunfei;

use async_trait::async_trait;
use axum::body::Body;
use axum::response::Response;

use crate::common::AppResult;
use crate::dto::ChatCompletionResponse;
use crate::relay::RelayInfo;

#[async_trait]
pub trait Adaptor: Send + Sync {
    fn name(&self) -> &'static str;
    fn support_stream_options(&self) -> bool {
        false
    }
    async fn relay_chat(&self, info: &RelayInfo, body: &[u8]) -> AppResult<ChatCompletionResponse>;
    async fn relay_chat_stream(&self, info: &RelayInfo, body: &[u8]) -> AppResult<Response<Body>>;
}

pub trait TaskAdaptor: Send + Sync {
    fn name(&self) -> &'static str;
    fn relay_task_create(&self, info: &RelayInfo, body: &[u8]) -> impl std::future::Future<Output = AppResult<(String, serde_json::Value)>> + Send;
}
