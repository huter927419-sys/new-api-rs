use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct Task {
    pub id: i64,
    pub task_id: String,
    pub upstream_task_id: String,
    pub user_id: i64,
    pub token_id: i64,
    pub channel_id: i64,
    pub model: String,
    pub action: String,
    pub status: String,
    pub quota: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub properties: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Task {
    pub async fn create_with_upstream(
        pool: &DbPool,
        task_id: &str,
        upstream_task_id: &str,
        user_id: i64,
        token_id: i64,
        channel_id: i64,
        model: &str,
        action: &str,
        pre_quota: i64,
        properties: &str,
    ) -> anyhow::Result<Self> {
        let now = chrono::Utc::now().timestamp();
        let id = sqlx::query(
            "INSERT INTO tasks (task_id, upstream_task_id, user_id, token_id, channel_id, model, action, status, quota, properties, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 'pending', ?, ?, ?, ?)",
        )
        .bind(task_id)
        .bind(upstream_task_id)
        .bind(user_id)
        .bind(token_id)
        .bind(channel_id)
        .bind(model)
        .bind(action)
        .bind(pre_quota)
        .bind(properties)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?
        .last_insert_id()
        .unwrap_or(0);

        Ok(Self {
            id,
            task_id: task_id.to_string(),
            upstream_task_id: upstream_task_id.to_string(),
            user_id,
            token_id,
            channel_id,
            model: model.to_string(),
            action: action.to_string(),
            status: "pending".into(),
            quota: pre_quota,
            prompt_tokens: 0,
            completion_tokens: 0,
            properties: properties.to_string(),
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn find_by_task_id(pool: &DbPool, task_id: &str) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, Task>(
            "SELECT id, task_id, upstream_task_id, user_id, token_id, channel_id, model, action, status, quota,
                    prompt_tokens, completion_tokens, properties, created_at, updated_at
             FROM tasks WHERE task_id = ?",
        )
        .bind(task_id)
        .fetch_optional(pool)
        .await?)
    }

    /// Atomically mark a task terminal; returns the updated row only for the first caller.
    pub async fn claim_terminal_settlement(
        pool: &DbPool,
        task_id: &str,
        status: &str,
        properties: &str,
    ) -> anyhow::Result<Option<Self>> {
        let now = chrono::Utc::now().timestamp();
        let updated = sqlx::query(
            "UPDATE tasks SET status = ?, properties = ?, updated_at = ?
             WHERE task_id = ? AND status NOT IN ('success', 'failed')",
        )
        .bind(status)
        .bind(properties)
        .bind(now)
        .bind(task_id)
        .execute(pool)
        .await?;
        if updated.rows_affected() == 0 {
            return Ok(None);
        }
        Self::find_by_task_id(pool, task_id).await
    }

    pub async fn update_status(
        pool: &DbPool,
        task_id: &str,
        status: &str,
        properties: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        quota: i64,
    ) -> anyhow::Result<()> {
        let now = chrono::Utc::now().timestamp();
        sqlx::query(
            "UPDATE tasks SET status = ?, properties = ?, prompt_tokens = ?, completion_tokens = ?, quota = ?, updated_at = ? WHERE task_id = ?",
        )
        .bind(status)
        .bind(properties)
        .bind(prompt_tokens)
        .bind(completion_tokens)
        .bind(quota)
        .bind(now)
        .bind(task_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
