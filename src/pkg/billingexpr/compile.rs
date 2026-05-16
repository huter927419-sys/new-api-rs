use std::collections::{HashMap, HashSet};
use std::sync::{OnceLock, RwLock};

use sha2::{Digest, Sha256};

pub const DEFAULT_EXPR_VERSION: i32 = 1;

static EXPR_CACHE: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();

fn cache() -> &'static RwLock<HashMap<String, String>> {
    EXPR_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

pub fn expr_hash(expr: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(expr.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn parse_expr_version(expr_str: &str) -> (i32, &str) {
    if let Some(body) = expr_str.strip_prefix("v1:") {
        (1, body)
    } else {
        (DEFAULT_EXPR_VERSION, expr_str)
    }
}

/// Extract identifier-like tokens used in expression (best-effort for auto-exclusion).
pub fn used_vars(expr_str: &str) -> HashSet<String> {
    let (_, body) = parse_expr_version(expr_str);
    let mut vars = HashSet::new();
    for token in ["p", "c", "len", "cr", "cc", "cc1h", "img", "img_o", "ai", "ao"] {
        if body.contains(token) {
            vars.insert(token.to_string());
        }
    }
    vars
}

pub fn cache_body(expr: &str) -> String {
    let hash = expr_hash(expr);
    let (_, body) = parse_expr_version(expr);
    if let Ok(mut c) = cache().write() {
        if c.len() > 256 {
            c.clear();
        }
        c.insert(hash, body.to_string());
    }
    body.to_string()
}
