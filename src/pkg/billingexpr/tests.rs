#[cfg(test)]
mod tests {
    use super::super::{build_token_params, compute_tiered_quota, run_expr, BillingSnapshot, RequestInput, TokenParams, DEFAULT_QUOTA_PER_UNIT, expr_hash};

    #[test]
    fn eval_simple_tier() {
        let (cost, trace) = run_expr(
            "tier(\"base\", p * 2.5 + c * 15)",
            &TokenParams {
                p: 1000.0,
                c: 500.0,
                len: 1000.0,
                ..Default::default()
            },
            &RequestInput::default(),
        )
        .unwrap();
        assert_eq!(trace.matched_tier, "base");
        assert!((cost - (1000.0 * 2.5 + 500.0 * 15.0)).abs() < 0.01);
    }

    #[test]
    fn video_fixed_price() {
        let snap = BillingSnapshot {
            billing_mode: "expr".into(),
            model_name: "sora-2".into(),
            expr_string: "tier(\"video\", 100000)".into(),
            expr_hash: expr_hash("tier(\"video\", 100000)"),
            group_ratio: 1.0,
            quota_per_unit: DEFAULT_QUOTA_PER_UNIT,
            expr_version: 1,
        };
        let params = TokenParams::default();
        let result = compute_tiered_quota(&snap, &params, &RequestInput::default()).unwrap();
        assert_eq!(result.actual_quota_after_group, 50_000);
    }

    #[test]
    fn tiered_quota_conversion() {
        let snap = BillingSnapshot {
            billing_mode: "expr".into(),
            model_name: "gpt-4o".into(),
            expr_string: "tier(\"base\", p * 2.5 + c * 15)".into(),
            expr_hash: expr_hash("tier(\"base\", p * 2.5 + c * 15)"),
            group_ratio: 1.0,
            quota_per_unit: DEFAULT_QUOTA_PER_UNIT,
            expr_version: 1,
        };
        let usage = crate::dto::Usage {
            prompt_tokens: 1000,
            completion_tokens: 500,
            total_tokens: 1500,
        };
        let params = build_token_params(&snap.expr_string, &usage, 0.0, 0.0);
        let result = compute_tiered_quota(&snap, &params, &RequestInput::default()).unwrap();
        assert!(result.actual_quota_after_group > 0);
    }
}
