use crate::common::{AppError, AppResult};
use crate::dto::{CreateTokenRequest, TokenListResponse, TokenView, UserQuotaInfo};
use crate::model::{DbPool, Token, User};
use uuid::Uuid;

const MAX_TOKENS_PER_USER: i64 = 50;

pub fn user_quota_info(user: &User) -> UserQuotaInfo {
    let snap = user.quota_snapshot();
    UserQuotaInfo {
        quota_limit: snap.quota_limit,
        used_quota: snap.used_quota,
        available_quota: if snap.unlimited {
            -1
        } else {
            snap.available_quota
        },
        unlimited: snap.unlimited,
    }
}

fn token_to_view(token: &Token, user: &User) -> TokenView {
    TokenView {
        id: token.id,
        name: token.name.clone(),
        key: token.key.clone(),
        group: token.group_name.clone(),
        status: token.status,
        expired_time: token.expired_time,
        used_quota: token.used_quota,
        user_quota: user_quota_info(user),
    }
}

pub async fn create_token(
    pool: &DbPool,
    user_id: i64,
    req: CreateTokenRequest,
) -> AppResult<TokenView> {
    if req.name.trim().is_empty() {
        return Err(AppError::msg("token name is required"));
    }

    let user = User::get_by_id(pool, user_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized("user not found".into()))?;

    if !user.is_quota_unlimited() && user.available_quota() <= 0 {
        return Err(AppError::msg(crate::i18n::translate("Insufficient quota", "en")));
    }

    let active = Token::count_by_user(pool, user_id)
        .await
        .map_err(AppError::Internal)?;
    if active >= MAX_TOKENS_PER_USER && !user.is_admin() {
        return Err(AppError::msg(format!(
            "token limit reached ({MAX_TOKENS_PER_USER} active keys per user)"
        )));
    }

    let group = req
        .group
        .filter(|g| !g.is_empty())
        .unwrap_or_else(|| user.group_name.clone());
    let expired_time = if req.expired_time == 0 {
        -1
    } else {
        req.expired_time
    };

    let key = format!("sk-{}", Uuid::new_v4().simple());
    let token = Token::create_for_user(pool, user_id, req.name.trim(), &key, &group, expired_time)
        .await
        .map_err(AppError::Internal)?;

    Ok(token_to_view(&token, &user))
}

pub async fn list_tokens(pool: &DbPool, user_id: i64) -> AppResult<TokenListResponse> {
    let user = User::get_by_id(pool, user_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized("user not found".into()))?;

    let tokens = Token::list_by_user(pool, user_id)
        .await
        .map_err(AppError::Internal)?;

    let user_quota = user_quota_info(&user);
    Ok(TokenListResponse {
        tokens: tokens
            .iter()
            .map(|t| token_to_view(t, &user))
            .collect(),
        user_quota,
    })
}

pub async fn disable_token(pool: &DbPool, user_id: i64, token_id: i64) -> AppResult<bool> {
    Token::disable(pool, token_id, user_id)
        .await
        .map_err(AppError::Internal)
}
