use std::time::Duration;

use crate::model::DbPool;
use crate::service::quota;

use crate::dto::Usage;
use crate::middleware::token_auth::RelayContext;
use crate::model::log::{LOG_TYPE_CONSUME, LOG_TYPE_REFUND, RecordConsumeParams};
use crate::model::{Channel, ConsumeLog, Task, Token, User};
use crate::relay::RelayInfo;
use crate::relay::channel::task::openai_video::{fetch_video_status, map_upstream_status, submit_video};

pub struct TaskSubmitResult {
    pub local_task_id: String,
    pub upstream_task_id: String,
    pub status: String,
    pub model: String,
    pub properties: String,
}

pub async fn submit_video_task(
    pool: &DbPool,
    relay_ctx: &RelayContext,
    channel: &Channel,
    model: &str,
    body: &[u8],
) -> anyhow::Result<TaskSubmitResult> {
    let cap = crate::setting::max_pre_consume_quota();
    let pre_quota = crate::service::billing::calculate_quota(
        pool,
        model,
        &Usage::default(),
        Some(body),
    )
    .await?
    .max(1000)
    .min(cap);

    let reservation = quota::reserve(pool, &relay_ctx.auth, pre_quota)
        .await
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let info = RelayInfo::new(channel.clone(), crate::types::RelayFormat::OpenAIChat, model.into());
    let upstream = match submit_video(&info, body).await {
        Ok(u) => u,
        Err(e) => {
            let _ = quota::release(pool, &relay_ctx.auth, reservation).await;
            return Err(anyhow::anyhow!(e.to_string()));
        }
    };

    let local_id = format!("task_{}", uuid::Uuid::new_v4().simple());
    let props = serde_json::to_string(&upstream)?;

    Task::create_with_upstream(
        pool,
        &local_id,
        &upstream.id,
        relay_ctx.auth.user.id,
        relay_ctx.auth.token.id,
        channel.id,
        model,
        "video",
        pre_quota,
        &props,
    )
    .await?;

    ConsumeLog::record(
        pool,
        RecordConsumeParams {
            user_id: relay_ctx.auth.user.id,
            token_id: relay_ctx.auth.token.id,
            channel_id: channel.id,
            username: relay_ctx.auth.user.username.clone(),
            token_name: relay_ctx.auth.token.name.clone(),
            model_name: model.to_string(),
            prompt_tokens: 0,
            completion_tokens: 0,
            quota: pre_quota,
            log_type: LOG_TYPE_CONSUME,
            is_stream: false,
            use_time_secs: 0,
            group_name: relay_ctx.group.clone(),
            content: "video task pre-consume".into(),
            ip: String::new(),
            request_id: local_id.clone(),
        },
    )
    .await?;

    let pool_bg = pool.clone();
    let local = local_id.clone();
    let channel_id = channel.id;
    tokio::spawn(async move {
        if let Err(e) = poll_video_task(pool_bg, local, channel_id).await {
            tracing::warn!("video task poll ended: {e}");
        }
    });

    Ok(TaskSubmitResult {
        local_task_id: local_id,
        upstream_task_id: upstream.id,
        status: map_upstream_status(&upstream.status),
        model: model.to_string(),
        properties: props,
    })
}

pub async fn poll_video_task(pool: DbPool, local_task_id: String, channel_id: i64) -> anyhow::Result<()> {
    for _ in 0..120 {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let Some(task) = Task::find_by_task_id(&pool, &local_task_id).await? else {
            break;
        };
        if task.status == "success" || task.status == "failed" {
            return Ok(());
        }
        if task.upstream_task_id.is_empty() {
            continue;
        }
        let Some(channel) = Channel::get_by_id(&pool, channel_id).await? else {
            break;
        };
        let info = RelayInfo::new(channel, crate::types::RelayFormat::OpenAIChat, task.model.clone());
        let upstream = match fetch_video_status(&info, &task.upstream_task_id).await {
            Ok(u) => u,
            Err(e) => {
                tracing::warn!("fetch video status: {e}");
                continue;
            }
        };
        let mapped = map_upstream_status(&upstream.status);
        let props = serde_json::to_string(&upstream)?;

        if mapped == "success" || mapped == "failed" {
            if let Some(claimed) =
                Task::claim_terminal_settlement(&pool, &local_task_id, &mapped, &props).await?
            {
                settle_video_delta(&pool, &claimed, &mapped).await?;
            }
            break;
        }
        Task::update_status(&pool, &local_task_id, &mapped, &props, 0, 0, task.quota).await?;
    }
    Ok(())
}

async fn settle_video_delta(pool: &DbPool, task: &Task, mapped: &str) -> anyhow::Result<()> {
    if task.status != "success" && task.status != "failed" {
        return Ok(());
    }

    let usage = Usage::default();
    let actual_quota = if mapped == "success" {
        crate::service::billing::calculate_quota(pool, &task.model, &usage, None).await?
    } else {
        0
    };

    let pre = task.quota;
    let delta = actual_quota - pre;
    if delta == 0 && mapped != "failed" {
        return Ok(());
    }

    let user = User::get_by_id(pool, task.user_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("user"))?;
    let token = Token::find_by_id(pool, task.token_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("token"))?;

    if !user.is_quota_unlimited() {
        if delta > 0 {
            User::try_reserve_quota(pool, task.user_id, delta)
                .await
                .map_err(|e| anyhow::anyhow!(e))?;
        } else if delta < 0 {
            User::refund_reserved_quota(pool, task.user_id, -delta).await?;
        }
    }

    if actual_quota > 0 {
        Token::touch_and_add_usage(pool, token.id, actual_quota).await?;
    }

    if delta > 0 {
        ConsumeLog::record(
            pool,
            RecordConsumeParams {
                user_id: task.user_id,
                token_id: task.token_id,
                channel_id: task.channel_id,
                username: user.username.clone(),
                token_name: token.name.clone(),
                model_name: task.model.clone(),
                prompt_tokens: 0,
                completion_tokens: 0,
                quota: delta,
                log_type: LOG_TYPE_CONSUME,
                is_stream: false,
                use_time_secs: 0,
                group_name: String::new(),
                content: "video task settlement delta".into(),
                ip: String::new(),
                request_id: task.task_id.clone(),
            },
        )
        .await?;
    } else if mapped == "failed" {
        ConsumeLog::record(
            pool,
            RecordConsumeParams {
                user_id: task.user_id,
                token_id: task.token_id,
                channel_id: task.channel_id,
                username: user.username,
                token_name: token.name,
                model_name: task.model.clone(),
                prompt_tokens: 0,
                completion_tokens: 0,
                quota: task.quota,
                log_type: LOG_TYPE_REFUND,
                is_stream: false,
                use_time_secs: 0,
                group_name: String::new(),
                content: "video task failed refund".into(),
                ip: String::new(),
                request_id: task.task_id.clone(),
            },
        )
        .await?;
    }

    Task::update_status(pool, &task.task_id, mapped, &task.properties, 0, 0, actual_quota).await?;
    Ok(())
}

pub async fn refresh_task_from_upstream(pool: &DbPool, task: &Task) -> anyhow::Result<Task> {
    if task.upstream_task_id.is_empty() {
        return Ok(task.clone());
    }
    let channel = Channel::get_by_id(pool, task.channel_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("channel missing"))?;
    let info = RelayInfo::new(channel, crate::types::RelayFormat::OpenAIChat, task.model.clone());
    let upstream = fetch_video_status(&info, &task.upstream_task_id).await?;
    let mapped = map_upstream_status(&upstream.status);
    let props = serde_json::to_string(&upstream)?;
    if mapped == "success" || mapped == "failed" {
        if let Some(claimed) =
            Task::claim_terminal_settlement(pool, &task.task_id, &mapped, &props).await?
        {
            let _ = settle_video_delta(pool, &claimed, &mapped).await;
        }
    } else {
        Task::update_status(pool, &task.task_id, &mapped, &props, 0, 0, task.quota).await?;
    }
    Task::find_by_task_id(pool, &task.task_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("task missing"))
}
