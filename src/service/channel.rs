use crate::common::{AppError, AppResult};
use crate::model::Channel;
use crate::model::DbPool;

pub async fn select_channel(
    pool: &DbPool,
    group: &str,
    model: &str,
) -> AppResult<Channel> {
    Channel::pick_for_group(pool, group, model)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::msg(crate::i18n::translate("No available channel", "en")))
}
