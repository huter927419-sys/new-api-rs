use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub display_name: String,
    pub role: i32,
    pub status: i32,
    pub quota: i64,
    pub used_quota: i64,
    pub group_name: String,
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct UserQuotaSnapshot {
    pub quota_limit: i64,
    pub used_quota: i64,
    pub available_quota: i64,
    pub unlimited: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("insufficient user quota")]
pub struct InsufficientUserQuota;

impl User {
    pub fn is_admin(&self) -> bool {
        self.role >= 10
    }

    /// `quota <= 0` means no user-level cap (unlimited account).
    pub fn is_quota_unlimited(&self) -> bool {
        self.quota <= 0
    }

    pub fn available_quota(&self) -> i64 {
        if self.is_quota_unlimited() {
            i64::MAX
        } else {
            (self.quota - self.used_quota).max(0)
        }
    }

    pub fn quota_snapshot(&self) -> UserQuotaSnapshot {
        UserQuotaSnapshot {
            quota_limit: self.quota,
            used_quota: self.used_quota,
            available_quota: if self.is_quota_unlimited() {
                i64::MAX
            } else {
                self.available_quota()
            },
            unlimited: self.is_quota_unlimited(),
        }
    }

    pub async fn get_by_id(pool: &DbPool, id: i64) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, display_name, role, status, quota, used_quota, group_name FROM users WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?)
    }

    pub async fn get_by_username(pool: &DbPool, username: &str) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, display_name, role, status, quota, used_quota, group_name FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(pool)
        .await?)
    }

    /// Atomically reserve user-level quota. Skipped when account is unlimited (`quota <= 0`).
    pub async fn try_reserve_quota(pool: &DbPool, user_id: i64, amount: i64) -> Result<(), InsufficientUserQuota> {
        if amount <= 0 {
            return Ok(());
        }
        let result = sqlx::query(
            "UPDATE users SET used_quota = used_quota + ?
             WHERE id = ? AND (quota <= 0 OR used_quota + ? <= quota)",
        )
        .bind(amount)
        .bind(user_id)
        .bind(amount)
        .execute(pool)
        .await
        .map_err(|_| InsufficientUserQuota)?;

        if result.rows_affected() == 0 {
            return Err(InsufficientUserQuota);
        }
        Ok(())
    }

    pub async fn refund_reserved_quota(pool: &DbPool, user_id: i64, amount: i64) -> anyhow::Result<()> {
        if amount <= 0 {
            return Ok(());
        }
        sqlx::query(
            "UPDATE users SET used_quota = CASE WHEN used_quota >= ? THEN used_quota - ? ELSE 0 END WHERE id = ?",
        )
        .bind(amount)
        .bind(amount)
        .bind(user_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
