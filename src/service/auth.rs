use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::common::{AppError, AppResult};
use crate::model::{DbPool, Token, User};

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub token: Token,
    pub user: User,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SessionClaims {
    pub sub: i64,
    pub username: String,
    pub exp: usize,
}

pub fn hash_password(password: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    hex::encode(hasher.finalize())
}

pub async fn login(pool: &DbPool, username: &str, password: &str) -> AppResult<String> {
    let user = User::get_by_username(pool, username)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized("invalid username or password".into()))?;

    if user.password_hash != hash_password(password) {
        return Err(AppError::Unauthorized("invalid username or password".into()));
    }
    if user.status != 1 {
        return Err(AppError::Unauthorized(crate::i18n::translate("Unauthorized", "en")));
    }

    issue_session_token(&user)
}

pub fn issue_session_token(user: &User) -> AppResult<String> {
    let secret = session_secret();
    let exp = (chrono::Utc::now() + chrono::Duration::days(7)).timestamp() as usize;
    let claims = SessionClaims {
        sub: user.id,
        username: user.username.clone(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::msg(e.to_string()))
}

pub fn verify_session_token(token: &str) -> AppResult<SessionClaims> {
    let secret = session_secret();
    decode::<SessionClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|d| d.claims)
    .map_err(|_| AppError::Unauthorized("invalid session".into()))
}

pub async fn authenticate_api_key(pool: &DbPool, raw_key: &str) -> AppResult<AuthContext> {
    let key = raw_key.trim();
    if key.is_empty() {
        return Err(AppError::Unauthorized("missing api key".into()));
    }

    let token = Token::find_by_key(pool, key)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized(crate::i18n::translate("Invalid token", "en")))?;

    if !token.is_active() {
        return Err(AppError::Unauthorized(crate::i18n::translate("Invalid token", "en")));
    }

    if token.is_expired() {
        return Err(AppError::Unauthorized(crate::i18n::translate("Token expired", "en")));
    }

    let user = User::get_by_id(pool, token.user_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or_else(|| AppError::Unauthorized("user not found".into()))?;

    if user.status != 1 {
        return Err(AppError::Unauthorized(crate::i18n::translate("Unauthorized", "en")));
    }

    if !user.is_quota_unlimited() && user.available_quota() <= 0 {
        return Err(AppError::msg(crate::i18n::translate("Insufficient quota", "en")));
    }

    Ok(AuthContext { token, user })
}

fn session_secret() -> String {
    std::env::var("SESSION_SECRET").unwrap_or_else(|_| "new-api-rs-dev-secret".into())
}
