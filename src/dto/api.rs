use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            message: String::new(),
            data: Some(data),
        }
    }

    pub fn err(message: impl Into<String>) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            message: message.into(),
            data: None,
        }
    }
}

/// Create a new API key under the logged-in user. Quota is shared at user level.
#[derive(Debug, Deserialize)]
pub struct CreateTokenRequest {
    pub name: String,
    #[serde(default)]
    pub group: Option<String>,
    /// Unix timestamp; `-1` or omit = never expires.
    #[serde(default = "default_never_expire")]
    pub expired_time: i64,
}

fn default_never_expire() -> i64 {
    -1
}

#[derive(Debug, Serialize)]
pub struct UserQuotaInfo {
    pub quota_limit: i64,
    pub used_quota: i64,
    pub available_quota: i64,
    pub unlimited: bool,
}

#[derive(Debug, Serialize)]
pub struct TokenView {
    pub id: i64,
    pub name: String,
    pub key: String,
    pub group: String,
    pub status: i32,
    pub expired_time: i64,
    pub used_quota: i64,
    pub user_quota: UserQuotaInfo,
}

#[derive(Debug, Serialize)]
pub struct TokenListResponse {
    pub tokens: Vec<TokenView>,
    pub user_quota: UserQuotaInfo,
}

#[derive(Debug, Serialize)]
pub struct DisableTokenResponse {
    pub id: i64,
    pub disabled: bool,
}
