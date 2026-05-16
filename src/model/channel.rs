use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Channel {
    pub id: i64,
    pub r#type: i32,
    pub key: String,
    pub status: i32,
    pub name: String,
    pub weight: i32,
    pub base_url: String,
    pub models: String,
    pub group_name: String,
    pub priority: i32,
}

impl Channel {
    pub fn supports_model(&self, model: &str) -> bool {
        if self.models.trim().is_empty() {
            return true;
        }
        self.models
            .split(',')
            .any(|m| m.trim().eq_ignore_ascii_case(model))
    }

    pub async fn pick_for_group(
        pool: &DbPool,
        group: &str,
        model: &str,
    ) -> anyhow::Result<Option<Self>> {
        let channels = sqlx::query_as::<_, Channel>(
            "SELECT id, type, key, status, name, weight, base_url, models, group_name, priority
             FROM channels WHERE status = 1 AND group_name = ? ORDER BY priority DESC, weight DESC, id ASC",
        )
        .bind(group)
        .fetch_all(pool)
        .await?;

        Ok(channels.into_iter().find(|c| c.supports_model(model)))
    }

    pub async fn get_by_id(pool: &DbPool, id: i64) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, Channel>(
            "SELECT id, type, key, status, name, weight, base_url, models, group_name, priority FROM channels WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?)
    }

    pub async fn list_enabled(pool: &DbPool) -> anyhow::Result<Vec<Self>> {
        Ok(sqlx::query_as::<_, Channel>(
            "SELECT id, type, key, status, name, weight, base_url, models, group_name, priority
             FROM channels WHERE status = 1 ORDER BY priority DESC, id ASC",
        )
        .fetch_all(pool)
        .await?)
    }

    pub async fn increase_used_quota(pool: &DbPool, channel_id: i64, quota: i64) -> anyhow::Result<()> {
        let _ = (pool, channel_id, quota);
        // channels table has no used_quota in MVP schema; extend in future migration
        Ok(())
    }

    pub fn all_model_ids(&self) -> Vec<String> {
        if self.models.trim().is_empty() {
            return vec![];
        }
        self.models
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}
