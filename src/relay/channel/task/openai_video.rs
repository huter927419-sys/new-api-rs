use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::common::{AppError, AppResult};
use crate::relay::RelayInfo;

#[derive(Debug, Deserialize, Serialize)]
pub struct UpstreamVideoTask {
    pub id: String,
    pub status: String,
    pub model: Option<String>,
    #[serde(default)]
    pub progress: Option<i32>,
    #[serde(flatten)]
    pub extra: Value,
}

pub async fn submit_video(info: &RelayInfo, body: &[u8]) -> AppResult<UpstreamVideoTask> {
    let base = info.base_url().trim_end_matches('/');
    let url = format!("{base}/v1/videos");
    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header(AUTHORIZATION, format!("Bearer {}", info.api_key()))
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

pub async fn fetch_video_status(info: &RelayInfo, upstream_id: &str) -> AppResult<UpstreamVideoTask> {
    let base = info.base_url().trim_end_matches('/');
    let url = format!("{base}/v1/videos/{upstream_id}");
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .header(AUTHORIZATION, format!("Bearer {}", info.api_key()))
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

pub fn map_upstream_status(status: &str) -> String {
    match status {
        "queued" | "pending" => "pending".into(),
        "in_progress" | "processing" | "running" => "running".into(),
        "completed" | "succeeded" | "success" => "success".into(),
        "failed" | "error" => "failed".into(),
        other => other.to_string(),
    }
}
