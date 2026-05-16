use crate::model::DbPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ModelRatio {
    pub model_name: String,
    pub model_ratio: f64,
    pub completion_ratio: f64,
    pub fixed_price: f64,
}

impl ModelRatio {
    pub async fn get(pool: &DbPool, model: &str) -> anyhow::Result<Self> {
        if let Some(r) = sqlx::query_as::<_, ModelRatio>(
            "SELECT model_name, model_ratio, completion_ratio, fixed_price FROM model_ratios WHERE model_name = ?",
        )
        .bind(model)
        .fetch_optional(pool)
        .await?
        {
            return Ok(r);
        }
        Ok(Self {
            model_name: model.to_string(),
            model_ratio: 1.0,
            completion_ratio: 1.0,
            fixed_price: 0.0,
        })
    }
}
