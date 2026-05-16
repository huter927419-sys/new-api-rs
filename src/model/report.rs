use crate::model::DbPool;
use crate::setting::DatabaseKind;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct ModelUsageRow {
    pub model_name: String,
    pub request_count: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_quota: i64,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct DailyUsageRow {
    pub day: String,
    pub request_count: i64,
    pub total_quota: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize)]
pub struct UserUsageRow {
    pub user_id: i64,
    pub username: String,
    pub request_count: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_quota: i64,
}

pub async fn aggregate_by_model(
    pool: &DbPool,
    user_id: i64,
    start_ts: i64,
    end_ts: i64,
) -> anyhow::Result<Vec<ModelUsageRow>> {
    Ok(sqlx::query_as::<_, ModelUsageRow>(
        "SELECT model_name,
                COUNT(*) as request_count,
                COALESCE(SUM(prompt_tokens), 0) as prompt_tokens,
                COALESCE(SUM(completion_tokens), 0) as completion_tokens,
                COALESCE(SUM(quota), 0) as total_quota
         FROM logs
         WHERE user_id = ? AND log_type = 2
           AND created_at >= ? AND created_at <= ?
         GROUP BY model_name
         ORDER BY total_quota DESC",
    )
    .bind(user_id)
    .bind(start_ts)
    .bind(end_ts)
    .fetch_all(pool)
    .await?)
}

pub async fn aggregate_by_day(
    pool: &DbPool,
    db_kind: DatabaseKind,
    user_id: i64,
    start_ts: i64,
    end_ts: i64,
) -> anyhow::Result<Vec<DailyUsageRow>> {
    let day_expr = crate::common::db_sql::day_bucket_expr(db_kind, "created_at");
    let sql = format!(
        "SELECT {day_expr} as day,
                COUNT(*) as request_count,
                COALESCE(SUM(quota), 0) as total_quota,
                COALESCE(SUM(prompt_tokens), 0) as prompt_tokens,
                COALESCE(SUM(completion_tokens), 0) as completion_tokens
         FROM logs
         WHERE user_id = ? AND log_type = 2
           AND created_at >= ? AND created_at <= ?
         GROUP BY day
         ORDER BY day ASC"
    );
    Ok(sqlx::query_as::<_, DailyUsageRow>(&sql)
        .bind(user_id)
        .bind(start_ts)
        .bind(end_ts)
        .fetch_all(pool)
        .await?)
}

pub async fn aggregate_all_users_by_model(
    pool: &DbPool,
    start_ts: i64,
    end_ts: i64,
    limit: i64,
) -> anyhow::Result<Vec<ModelUsageRow>> {
    Ok(sqlx::query_as::<_, ModelUsageRow>(
        "SELECT model_name,
                COUNT(*) as request_count,
                COALESCE(SUM(prompt_tokens), 0) as prompt_tokens,
                COALESCE(SUM(completion_tokens), 0) as completion_tokens,
                COALESCE(SUM(quota), 0) as total_quota
         FROM logs
         WHERE log_type = 2 AND created_at >= ? AND created_at <= ?
         GROUP BY model_name
         ORDER BY total_quota DESC
         LIMIT ?",
    )
    .bind(start_ts)
    .bind(end_ts)
    .bind(limit)
    .fetch_all(pool)
    .await?)
}

pub async fn aggregate_all_users_by_user(
    pool: &DbPool,
    start_ts: i64,
    end_ts: i64,
    limit: i64,
) -> anyhow::Result<Vec<UserUsageRow>> {
    Ok(sqlx::query_as::<_, UserUsageRow>(
        "SELECT l.user_id,
                COALESCE(NULLIF(l.username, ''), u.username, '') as username,
                COUNT(*) as request_count,
                COALESCE(SUM(l.prompt_tokens), 0) as prompt_tokens,
                COALESCE(SUM(l.completion_tokens), 0) as completion_tokens,
                COALESCE(SUM(l.quota), 0) as total_quota
         FROM logs l
         LEFT JOIN users u ON u.id = l.user_id
         WHERE l.log_type = 2 AND l.created_at >= ? AND l.created_at <= ?
         GROUP BY l.user_id, COALESCE(NULLIF(l.username, ''), u.username, '')
         ORDER BY total_quota DESC
         LIMIT ?",
    )
    .bind(start_ts)
    .bind(end_ts)
    .bind(limit)
    .fetch_all(pool)
    .await?)
}
