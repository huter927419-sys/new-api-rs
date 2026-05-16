use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Token {
    pub id: i64,
    pub user_id: i64,
    pub key: String,
    pub name: String,
    pub status: i32,
    pub remain_quota: i64,
    pub unlimited_quota: i32,
    pub used_quota: i64,
    pub group_name: String,
    pub expired_time: i64,
}

impl Token {
    pub fn is_active(&self) -> bool {
        self.status == 1
    }

    pub fn is_expired(&self) -> bool {
        self.expired_time > 0 && self.expired_time < chrono::Utc::now().timestamp()
    }

    pub async fn find_by_key(pool: &DbPool, key: &str) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, Token>(
            "SELECT id, user_id, key, name, status, remain_quota, unlimited_quota, used_quota, group_name, expired_time
             FROM tokens WHERE key = ? AND status = 1",
        )
        .bind(key)
        .fetch_optional(pool)
        .await?)
    }

    pub async fn find_by_id(pool: &DbPool, id: i64) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, Token>(
            "SELECT id, user_id, key, name, status, remain_quota, unlimited_quota, used_quota, group_name, expired_time
             FROM tokens WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?)
    }

    pub async fn list_by_user(pool: &DbPool, user_id: i64) -> anyhow::Result<Vec<Self>> {
        Ok(sqlx::query_as::<_, Token>(
            "SELECT id, user_id, key, name, status, remain_quota, unlimited_quota, used_quota, group_name, expired_time
             FROM tokens WHERE user_id = ? ORDER BY id DESC",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?)
    }

    pub async fn count_by_user(pool: &DbPool, user_id: i64) -> anyhow::Result<i64> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM tokens WHERE user_id = ? AND status = 1")
                .bind(user_id)
                .fetch_one(pool)
                .await?;
        Ok(row.0)
    }

    /// Create an API key bound to `user_id`. Quota is enforced on the user, not per token.
    pub async fn create_for_user(
        pool: &DbPool,
        user_id: i64,
        name: &str,
        key: &str,
        group: &str,
        expired_time: i64,
    ) -> anyhow::Result<Self> {
        let now = chrono::Utc::now().timestamp();
        let id = sqlx::query(
            "INSERT INTO tokens (user_id, key, name, remain_quota, unlimited_quota, group_name, expired_time, created_at, accessed_at)
             VALUES (?, ?, ?, 0, 0, ?, ?, ?, ?)",
        )
        .bind(user_id)
        .bind(key)
        .bind(name)
        .bind(group)
        .bind(expired_time)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?
        .last_insert_id()
        .unwrap_or(0);

        Ok(Self {
            id,
            user_id,
            key: key.to_string(),
            name: name.to_string(),
            status: 1,
            remain_quota: 0,
            unlimited_quota: 0,
            used_quota: 0,
            group_name: group.to_string(),
            expired_time,
        })
    }

    pub async fn touch_and_add_usage(pool: &DbPool, id: i64, quota: i64) -> anyhow::Result<()> {
        if quota <= 0 {
            return Ok(());
        }
        let now = chrono::Utc::now().timestamp();
        sqlx::query(
            "UPDATE tokens SET accessed_at = ?, used_quota = used_quota + ? WHERE id = ?",
        )
        .bind(now)
        .bind(quota)
        .bind(id)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn disable(pool: &DbPool, id: i64, user_id: i64) -> anyhow::Result<bool> {
        let result = sqlx::query("UPDATE tokens SET status = 0 WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
