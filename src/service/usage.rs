use std::time::Instant;

use crate::dto::Usage;
use crate::model::log::{LOG_TYPE_CONSUME, LOG_TYPE_REFUND, RecordConsumeParams};
use crate::model::{ConsumeLog, DbPool, Token, User};
use crate::service::auth::AuthContext;
use crate::service::billing;
use crate::service::quota::QuotaReservation;

#[derive(Debug, Clone)]
pub struct SettleContext {
    pub auth: AuthContext,
    pub channel_id: i64,
    pub model: String,
    pub group: String,
    pub is_stream: bool,
    pub ip: String,
    pub request_id: String,
    pub started: Instant,
    pub user_reserved: i64,
}

impl SettleContext {
    pub fn from_reservation(
        auth: AuthContext,
        channel_id: i64,
        model: String,
        group: String,
        is_stream: bool,
        ip: String,
        request_id: String,
        reservation: QuotaReservation,
    ) -> Self {
        Self {
            auth,
            channel_id,
            model,
            group,
            is_stream,
            ip,
            request_id,
            started: Instant::now(),
            user_reserved: reservation.user_amount,
        }
    }

    pub fn reserved_amount(&self) -> i64 {
        self.user_reserved
    }
}

pub async fn settle_chat_usage(
    pool: &DbPool,
    ctx: &SettleContext,
    usage: &Usage,
    request_body: Option<&[u8]>,
) -> anyhow::Result<i64> {
    let quota = billing::calculate_quota(pool, &ctx.model, usage, request_body).await?;
    let use_time = ctx.started.elapsed().as_secs() as i64;
    let content = format!(
        "billing settled: prompt {}, completion {}, quota {}",
        usage.prompt_tokens, usage.completion_tokens, quota
    );

    if !ctx.auth.user.is_quota_unlimited() {
        let user_delta = quota - ctx.user_reserved;
        if user_delta > 0 {
            User::try_reserve_quota(pool, ctx.auth.user.id, user_delta)
                .await
                .map_err(|e| anyhow::anyhow!(e))?;
        } else if user_delta < 0 {
            User::refund_reserved_quota(pool, ctx.auth.user.id, -user_delta).await?;
        }
    }

    Token::touch_and_add_usage(pool, ctx.auth.token.id, quota).await?;

    ConsumeLog::record(
        pool,
        RecordConsumeParams {
            user_id: ctx.auth.user.id,
            token_id: ctx.auth.token.id,
            channel_id: ctx.channel_id,
            username: ctx.auth.user.username.clone(),
            token_name: ctx.auth.token.name.clone(),
            model_name: ctx.model.clone(),
            prompt_tokens: usage.prompt_tokens as i64,
            completion_tokens: usage.completion_tokens as i64,
            quota,
            log_type: LOG_TYPE_CONSUME,
            is_stream: ctx.is_stream,
            use_time_secs: use_time,
            group_name: ctx.group.clone(),
            content,
            ip: ctx.ip.clone(),
            request_id: ctx.request_id.clone(),
        },
    )
    .await?;

    Ok(quota)
}

pub async fn refund_pre_consume(
    pool: &DbPool,
    ctx: &SettleContext,
    reason: &str,
) -> anyhow::Result<()> {
    if ctx.user_reserved <= 0 {
        return Ok(());
    }

    User::refund_reserved_quota(pool, ctx.auth.user.id, ctx.user_reserved).await?;

    ConsumeLog::record(
        pool,
        RecordConsumeParams {
            user_id: ctx.auth.user.id,
            token_id: ctx.auth.token.id,
            channel_id: ctx.channel_id,
            username: ctx.auth.user.username.clone(),
            token_name: ctx.auth.token.name.clone(),
            model_name: ctx.model.clone(),
            prompt_tokens: 0,
            completion_tokens: 0,
            quota: ctx.user_reserved,
            log_type: LOG_TYPE_REFUND,
            is_stream: ctx.is_stream,
            use_time_secs: ctx.started.elapsed().as_secs() as i64,
            group_name: ctx.group.clone(),
            content: reason.to_string(),
            ip: ctx.ip.clone(),
            request_id: ctx.request_id.clone(),
        },
    )
    .await?;
    Ok(())
}

pub async fn user_usage_summary(pool: &DbPool, user_id: i64) -> anyhow::Result<UserUsageSummary> {
    let total_quota = ConsumeLog::sum_quota_by_user(pool, user_id).await?;
    let user = User::get_by_id(pool, user_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("user not found"))?;
    let snap = user.quota_snapshot();
    Ok(UserUsageSummary {
        user_id,
        username: user.username,
        total_logged_quota: total_quota,
        user_used_quota: snap.used_quota,
        user_quota_limit: snap.quota_limit,
        available_quota: if snap.unlimited {
            -1
        } else {
            snap.available_quota
        },
        unlimited: snap.unlimited,
    })
}

#[derive(Debug, serde::Serialize)]
pub struct UserUsageSummary {
    pub user_id: i64,
    pub username: String,
    pub total_logged_quota: i64,
    pub user_used_quota: i64,
    pub user_quota_limit: i64,
    pub available_quota: i64,
    pub unlimited: bool,
}
