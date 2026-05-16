use super::compile::used_vars;
use super::types::TokenParams;
use crate::dto::Usage;

/// Build TokenParams from usage, applying p/c auto-exclusion when expr uses sub-vars.
pub fn build_token_params(expr: &str, usage: &Usage, cache_read: f64, cache_create: f64) -> TokenParams {
    let vars = used_vars(expr);
    let raw_p = usage.prompt_tokens as f64;
    let raw_c = usage.completion_tokens as f64;

    let mut p = raw_p;
    let c = raw_c;
    let cr = cache_read;
    let cc = cache_create;

    if vars.contains("cr") {
        p -= cr;
    }
    if vars.contains("cc") || vars.contains("cc1h") {
        p -= cc;
    }

    TokenParams {
        p: p.max(0.0),
        c: c.max(0.0),
        len: raw_p + cr + cc,
        cr,
        cc,
        ..Default::default()
    }
}
