pub mod common;
pub mod pkg;
pub mod constant;
pub mod controller;
pub mod dto;
pub mod i18n;
pub mod middleware;
pub mod model;
pub mod relay;
pub mod router;
pub mod service;
pub mod setting;
pub mod types;

use std::sync::Arc;

use axum::Router;
use crate::model::AppState;
use crate::setting::database_kind;

pub async fn build_app(database_url: &str) -> anyhow::Result<Router> {
    let cfg = setting::Config::from_env();
    let db_kind = database_kind(database_url);
    let pool = model::connect(database_url).await?;
    model::migrate(&pool).await?;
    model::seed_if_empty(&pool).await?;

    let state = Arc::new(AppState {
        pool,
        db_kind,
        relay_rate_limit: cfg.relay_rate_limit,
    });
    Ok(router::build_router(state))
}

pub use model::DbPool;
