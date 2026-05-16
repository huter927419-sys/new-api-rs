use crate::model::DbPool;

pub const LOG_TYPE_CONSUME: i32 = 2;
pub const LOG_TYPE_REFUND: i32 = 6;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct ConsumeLog {
    pub id: i64,
    pub user_id: i64,
    pub token_id: i64,
    pub channel_id: i64,
    pub username: String,
    pub token_name: String,
    pub model_name: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub quota: i64,
    pub log_type: i32,
    pub is_stream: i32,
    pub use_time_secs: i64,
    pub group_name: String,
    pub content: String,
    pub created_at: i64,
}

#[derive(Debug, Clone)]
pub struct RecordConsumeParams {
    pub user_id: i64,
    pub token_id: i64,
    pub channel_id: i64,
    pub username: String,
    pub token_name: String,
    pub model_name: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub quota: i64,
    pub log_type: i32,
    pub is_stream: bool,
    pub use_time_secs: i64,
    pub group_name: String,
    pub content: String,
    pub ip: String,
    pub request_id: String,
}

impl ConsumeLog {
    pub async fn record(pool: &DbPool, p: RecordConsumeParams) -> anyhow::Result<i64> {
        let now = chrono::Utc::now().timestamp();
        let id = sqlx::query(
            "INSERT INTO logs (
                user_id, token_id, channel_id, username, token_name, model_name,
                prompt_tokens, completion_tokens, quota, log_type, is_stream,
                use_time_secs, group_name, content, ip, request_id, created_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(p.user_id)
        .bind(p.token_id)
        .bind(p.channel_id)
        .bind(&p.username)
        .bind(&p.token_name)
        .bind(&p.model_name)
        .bind(p.prompt_tokens)
        .bind(p.completion_tokens)
        .bind(p.quota)
        .bind(p.log_type)
        .bind(if p.is_stream { 1 } else { 0 })
        .bind(p.use_time_secs)
        .bind(&p.group_name)
        .bind(&p.content)
        .bind(&p.ip)
        .bind(&p.request_id)
        .bind(now)
        .execute(pool)
        .await?
        .last_insert_id()
        .unwrap_or(0);
        Ok(id)
    }

    pub async fn list_by_user(
        pool: &DbPool,
        user_id: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<ConsumeLog>> {
        Ok(sqlx::query_as::<_, ConsumeLog>(
            "SELECT id, user_id, token_id, channel_id, username, token_name, model_name,
                    prompt_tokens, completion_tokens, quota, log_type, is_stream,
                    use_time_secs, group_name, content, created_at
             FROM logs WHERE user_id = ? AND log_type = 2
             ORDER BY id DESC LIMIT ? OFFSET ?",
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?)
    }

    pub async fn sum_quota_by_user(pool: &DbPool, user_id: i64) -> anyhow::Result<i64> {
        let row: (i64,) = sqlx::query_as(
            "SELECT COALESCE(SUM(quota), 0) FROM logs WHERE user_id = ? AND log_type = 2",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await?;
        Ok(row.0)
    }
}
