use super::run::run_expr;
use super::types::{BillingSnapshot, RequestInput, TieredResult, TokenParams};

pub fn quota_round(f: f64) -> i64 {
    f.round() as i64
}

pub fn quota_conversion(expr_output: f64, snap: &BillingSnapshot) -> f64 {
    match snap.expr_version {
        _ => expr_output / 1_000_000.0 * snap.quota_per_unit,
    }
}

pub fn compute_tiered_quota(
    snap: &BillingSnapshot,
    params: &TokenParams,
    request: &RequestInput,
) -> Result<TieredResult, String> {
    let (cost, trace) = run_expr(&snap.expr_string, params, request)?;
    let before = quota_conversion(cost, snap);
    let after = quota_round(before * snap.group_ratio);
    Ok(TieredResult {
        actual_quota_before_group: before,
        actual_quota_after_group: after,
        matched_tier: trace.matched_tier,
        crossed_tier: false,
    })
}
