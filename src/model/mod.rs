pub mod billing_expr;
pub mod channel;
pub mod log;
pub mod ratio;
pub mod report;
pub mod task;
pub mod token;
pub mod user;

use std::sync::Arc;

use sqlx::any::AnyPoolOptions;
use sqlx::AnyPool;

pub use billing_expr::ModelBillingExpr;
pub use channel::Channel;
pub use log::{ConsumeLog, RecordConsumeParams, LOG_TYPE_CONSUME, LOG_TYPE_REFUND};
pub use ratio::ModelRatio;
pub use report::{DailyUsageRow, ModelUsageRow, UserUsageRow};
pub use task::Task;
pub use token::Token;
pub use user::User;

pub type DbPool = AnyPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub db_kind: crate::setting::DatabaseKind,
    pub relay_rate_limit: crate::setting::RelayRateLimitConfig,
}

pub async fn connect(database_url: &str) -> anyhow::Result<DbPool> {
    sqlx::any::install_default_drivers();
    let pool = AnyPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;
    Ok(pool)
}

pub async fn migrate(pool: &DbPool) -> anyhow::Result<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

fn hash_password(password: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    hex::encode(hasher.finalize())
}

pub async fn seed_if_empty(pool: &DbPool) -> anyhow::Result<()> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if count.0 > 0 {
        return Ok(());
    }

    let now = chrono::Utc::now().timestamp();
    sqlx::query(
        "INSERT INTO users (username, password_hash, display_name, role, quota, group_name, created_at)
         VALUES ('root', ?, 'Root User', 100, 100000000, 'default', ?)",
    )
    .bind(hash_password("password"))
    .bind(now)
    .execute(pool)
    .await?;

    let channels = [
        (1, "OpenAI Demo", "https://api.openai.com", "gpt-4o-mini,gpt-4o,sora-2"),
        (43, "DeepSeek", "https://api.deepseek.com", "deepseek-chat,deepseek-reasoner"),
        (17, "Ali DashScope", "https://dashscope.aliyuncs.com/compatible-mode/v1", "qwen-plus,qwen-turbo"),
        (16, "Zhipu GLM", "https://open.bigmodel.cn/api/paas/v4", "glm-4-flash,glm-4-plus"),
        (25, "Moonshot", "https://api.moonshot.cn", "moonshot-v1-8k,moonshot-v1-32k"),
        (40, "SiliconFlow", "https://api.siliconflow.cn", "deepseek-ai/DeepSeek-V3"),
        (15, "Baidu ERNIE", "https://aip.baidubce.com", "ERNIE-4.0,ERNIE-Bot-turbo,ERNIE-Speed"),
        (18, "Xunfei Spark", "https://spark-api.xf-yun.com", "SparkDesk-v3.5,SparkDesk-v4.0"),
    ];

    for (typ, name, base, models) in channels {
        sqlx::query(
            "INSERT INTO channels (type, key, status, name, weight, base_url, models, group_name, priority, created_at)
             VALUES (?, '', 1, ?, 1, ?, ?, 'default', 0, ?)",
        )
        .bind(typ)
        .bind(name)
        .bind(base)
        .bind(models)
        .bind(now)
        .execute(pool)
        .await?;
    }

    tracing::info!("seeded root user (password: password) and domestic channel placeholders — set channel keys in DB");
    Ok(())
}

pub type SharedState = Arc<AppState>;
