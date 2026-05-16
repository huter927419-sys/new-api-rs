use crate::common::AppError;
use crate::common::AppResult;
use crate::model::{DbPool, User};
use crate::service::auth::AuthContext;

/// Amount reserved on the **user** account before upstream relay.
#[derive(Debug, Clone, Copy)]
pub struct QuotaReservation {
    pub user_amount: i64,
}

impl QuotaReservation {
    pub fn amount(&self) -> i64 {
        self.user_amount
    }
}

/// Reserve user-level quota. All tokens under the same user share one quota pool.
pub async fn reserve(pool: &DbPool, auth: &AuthContext, amount: i64) -> AppResult<QuotaReservation> {
    if amount <= 0 || auth.user.is_quota_unlimited() {
        return Ok(QuotaReservation { user_amount: 0 });
    }

    User::try_reserve_quota(pool, auth.user.id, amount)
        .await
        .map_err(|_| insufficient())?;

    Ok(QuotaReservation {
        user_amount: amount,
    })
}

pub async fn release(pool: &DbPool, auth: &AuthContext, reservation: QuotaReservation) -> AppResult<()> {
    if reservation.user_amount > 0 {
        User::refund_reserved_quota(pool, auth.user.id, reservation.user_amount)
            .await
            .map_err(AppError::Internal)?;
    }
    Ok(())
}

pub fn check_user_can_afford(user: &User, amount: i64) -> bool {
    if amount <= 0 || user.is_quota_unlimited() {
        return true;
    }
    user.available_quota() >= amount
}

fn insufficient() -> AppError {
    AppError::msg(crate::i18n::translate("Insufficient quota", "en"))
}
