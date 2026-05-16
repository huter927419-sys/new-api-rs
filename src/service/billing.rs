use crate::model::DbPool;
use crate::model::{ModelBillingExpr, ModelRatio, User};
use crate::pkg::billingexpr::{
    BillingSnapshot, DEFAULT_QUOTA_PER_UNIT, RequestInput, build_token_params, compute_tiered_quota,
    expr_hash, quota_round,
};

pub const QUOTA_SCALE: f64 = 500.0;

pub async fn calculate_quota(
    pool: &DbPool,
    model: &str,
    usage: &crate::dto::Usage,
    request_body: Option<&[u8]>,
) -> anyhow::Result<i64> {
    if let Some(expr_row) = ModelBillingExpr::get(pool, model).await? {
        if !expr_row.expr.is_empty() && expr_row.billing_mode == "expr" {
            let snap = BillingSnapshot {
                billing_mode: expr_row.billing_mode.clone(),
                model_name: model.to_string(),
                expr_string: expr_row.expr.clone(),
                expr_hash: expr_hash(&expr_row.expr),
                group_ratio: expr_row.group_ratio,
                quota_per_unit: DEFAULT_QUOTA_PER_UNIT,
                expr_version: 1,
            };
            let params = build_token_params(&expr_row.expr, usage, 0.0, 0.0);
            let request = RequestInput {
                headers: Default::default(),
                body: request_body.unwrap_or(&[]).to_vec(),
            };
            let result = compute_tiered_quota(&snap, &params, &request)
                .map_err(|e| anyhow::anyhow!(e))?;
            return Ok(result.actual_quota_after_group);
        }
    }

    let ratio = ModelRatio::get(pool, model).await?;
    Ok(calculate_ratio_quota(usage, &ratio))
}

pub fn calculate_ratio_quota(usage: &crate::dto::Usage, ratio: &ModelRatio) -> i64 {
    if ratio.fixed_price > 0.0 {
        return quota_round(ratio.fixed_price * QUOTA_SCALE * 1000.0);
    }
    let prompt = usage.prompt_tokens as f64 * ratio.model_ratio;
    let completion = usage.completion_tokens as f64 * ratio.completion_ratio;
    quota_round((prompt + completion) * QUOTA_SCALE)
}

pub async fn estimate_pre_consume(
    pool: &DbPool,
    model: &str,
    max_tokens: Option<u32>,
) -> anyhow::Result<i64> {
    let completion_hint = max_tokens.unwrap_or(1024) as u32;
    let usage = crate::dto::Usage {
        prompt_tokens: 512,
        completion_tokens: completion_hint,
        total_tokens: 512 + completion_hint,
    };
    let cap = crate::setting::max_pre_consume_quota();
    calculate_quota(pool, model, &usage, None)
        .await
        .map(|q| q.max(100).min(cap))
}

pub fn pre_check_user_quota(user: &User, needed: i64) -> bool {
    crate::service::quota::check_user_can_afford(user, needed)
}
