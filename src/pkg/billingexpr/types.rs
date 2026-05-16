use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenParams {
    pub p: f64,
    pub c: f64,
    pub len: f64,
    pub cr: f64,
    pub cc: f64,
    pub cc1h: f64,
    pub img: f64,
    pub img_o: f64,
    pub ai: f64,
    pub ao: f64,
}

#[derive(Debug, Clone, Default)]
pub struct TraceResult {
    pub matched_tier: String,
    pub cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingSnapshot {
    pub billing_mode: String,
    pub model_name: String,
    pub expr_string: String,
    pub expr_hash: String,
    pub group_ratio: f64,
    pub quota_per_unit: f64,
    pub expr_version: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TieredResult {
    pub actual_quota_before_group: f64,
    pub actual_quota_after_group: i64,
    pub matched_tier: String,
    pub crossed_tier: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RequestInput {
    pub headers: std::collections::HashMap<String, String>,
    pub body: Vec<u8>,
}
