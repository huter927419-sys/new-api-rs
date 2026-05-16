use crate::model::{DailyUsageRow, DbPool, ModelUsageRow, UserUsageRow};
use crate::setting::DatabaseKind;

#[derive(Debug, serde::Serialize)]
pub struct UsageReport {
    pub start_ts: i64,
    pub end_ts: i64,
    pub by_model: Vec<ModelUsageRow>,
    pub by_day: Vec<DailyUsageRow>,
}

pub async fn user_report(
    pool: &DbPool,
    db_kind: DatabaseKind,
    user_id: i64,
    start_ts: i64,
    end_ts: i64,
) -> anyhow::Result<UsageReport> {
    let by_model = crate::model::report::aggregate_by_model(pool, user_id, start_ts, end_ts).await?;
    let by_day =
        crate::model::report::aggregate_by_day(pool, db_kind, user_id, start_ts, end_ts).await?;
    Ok(UsageReport {
        start_ts,
        end_ts,
        by_model,
        by_day,
    })
}

pub async fn admin_model_report(
    pool: &DbPool,
    start_ts: i64,
    end_ts: i64,
    limit: i64,
) -> anyhow::Result<Vec<ModelUsageRow>> {
    crate::model::report::aggregate_all_users_by_model(pool, start_ts, end_ts, limit).await
}

pub async fn admin_user_report(
    pool: &DbPool,
    start_ts: i64,
    end_ts: i64,
    limit: i64,
) -> anyhow::Result<Vec<UserUsageRow>> {
    crate::model::report::aggregate_all_users_by_user(pool, start_ts, end_ts, limit).await
}
