use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ModelBillingExpr {
    pub model_name: String,
    pub expr: String,
    pub group_ratio: f64,
    pub billing_mode: String,
}

impl ModelBillingExpr {
    pub async fn get(pool: &DbPool, model: &str) -> anyhow::Result<Option<Self>> {
        Ok(sqlx::query_as::<_, ModelBillingExpr>(
            "SELECT model_name, expr, group_ratio, billing_mode FROM model_billing_exprs WHERE model_name = ?",
        )
        .bind(model)
        .fetch_optional(pool)
        .await?)
    }
}
