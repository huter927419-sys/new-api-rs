use std::time::Duration;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::common::rate_limit;
use crate::common::AppError;
use crate::middleware::token_auth::RelayContext;
use crate::model::SharedState;

fn client_ip(req: &Request) -> String {
    req.headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            req.headers()
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
        })
        .unwrap_or("unknown")
        .to_string()
}

pub async fn relay_rate_limit(
    State(state): State<SharedState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let cfg = &state.relay_rate_limit;
    if !cfg.enabled {
        return Ok(next.run(req).await);
    }

    let ip = client_ip(&req);
    let window = Duration::from_secs(60);

    if !rate_limit::allow(&format!("ip:{ip}"), cfg.ip_rpm, window) {
        return Err(AppError::TooManyRequests(crate::i18n::translate(
            "Rate limit exceeded",
            "en",
        )));
    }

    if let Some(ctx) = req.extensions().get::<RelayContext>() {
        let key = format!("token:{}", ctx.auth.token.id);
        if !rate_limit::allow(&key, cfg.token_rpm, window) {
            return Err(AppError::TooManyRequests(crate::i18n::translate(
                "Rate limit exceeded",
                "en",
            )));
        }
    }

    Ok(next.run(req).await)
}
