//! Integration tests: multi-token / multi-model billing must not over-issue user quota.

use new_api_rs::dto::Usage;
use new_api_rs::model::{connect, migrate, DbPool, Token, User};
use new_api_rs::service::auth::AuthContext;
use new_api_rs::service::billing;
use new_api_rs::service::quota;
use new_api_rs::service::usage::{SettleContext, settle_chat_usage};
use std::sync::Arc;
use std::time::Instant;

struct TestDb {
    _dir: tempfile::TempDir,
    pool: DbPool,
}

async fn test_db() -> TestDb {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("quota_test.db");
    let url = format!("sqlite:{}?mode=rwc", path.display());
    let pool = connect(&url).await.expect("connect");
    migrate(&pool).await.expect("migrate");
    TestDb { _dir: dir, pool }
}

async fn insert_user(pool: &DbPool, username: &str, quota: i64) -> User {
    let now = chrono::Utc::now().timestamp();
    let hash = new_api_rs::service::auth::hash_password("test");
    sqlx::query(
        "INSERT INTO users (username, password_hash, display_name, role, status, quota, used_quota, group_name, created_at)
         VALUES (?, ?, ?, 1, 1, ?, 0, 'default', ?)",
    )
    .bind(username)
    .bind(&hash)
    .bind(username)
    .bind(quota)
    .bind(now)
    .execute(pool)
    .await
    .expect("insert user");
    User::get_by_username(pool, username)
        .await
        .expect("get user")
        .expect("user exists")
}

async fn insert_token(pool: &DbPool, user_id: i64, key: &str, name: &str) -> Token {
    Token::create_for_user(pool, user_id, name, key, "default", -1)
        .await
        .expect("create token");
    Token::find_by_key(pool, key)
        .await
        .expect("find token")
        .expect("token exists")
}

fn auth_ctx(user: User, token: Token) -> AuthContext {
    AuthContext { user, token }
}

async fn reload_user(pool: &DbPool, id: i64) -> User {
    User::get_by_id(pool, id)
        .await
        .expect("get")
        .expect("user")
}

async fn simulate_settled_chat(
    pool: &DbPool,
    auth: &AuthContext,
    model: &str,
    usage: &Usage,
) -> i64 {
    let pre = billing::estimate_pre_consume(pool, model, Some(usage.completion_tokens as u32))
        .await
        .expect("pre");
    let reservation = quota::reserve(pool, auth, pre).await.expect("reserve");
    let ctx = SettleContext {
        auth: auth.clone(),
        channel_id: 1,
        model: model.to_string(),
        group: "default".into(),
        is_stream: false,
        ip: String::new(),
        request_id: uuid::Uuid::new_v4().to_string(),
        started: Instant::now(),
        user_reserved: reservation.user_amount,
    };
    settle_chat_usage(pool, &ctx, usage, None)
        .await
        .expect("settle")
}

async fn sum_token_used(pool: &DbPool, user_id: i64) -> i64 {
    let tokens = Token::list_by_user(pool, user_id).await.expect("list tokens");
    tokens.iter().map(|t| t.used_quota).sum()
}

async fn sum_consume_logs(pool: &DbPool, user_id: i64) -> i64 {
    new_api_rs::model::ConsumeLog::sum_quota_by_user(pool, user_id)
        .await
        .expect("sum logs")
}

fn assert_no_over_issue(user: &User) {
    assert!(
        user.quota <= 0 || user.used_quota <= user.quota,
        "OVER-ISSUE: used_quota {} > quota {}",
        user.used_quota,
        user.quota
    );
}

#[tokio::test]
async fn multi_key_same_model_sequential() {
    let db = test_db().await;
    let pool = &db.pool;
    let user = insert_user(&pool, "u_same_model", 500_000).await;
    let t1 = insert_token(&pool, user.id, "sk-key-a", "key-a").await;
    let t2 = insert_token(&pool, user.id, "sk-key-b", "key-b").await;

    let usage_a = Usage {
        prompt_tokens: 100,
        completion_tokens: 200,
        total_tokens: 300,
    };
    let usage_b = Usage {
        prompt_tokens: 50,
        completion_tokens: 80,
        total_tokens: 130,
    };

    let q_a = simulate_settled_chat(&pool, &auth_ctx(user.clone(), t1.clone()), "gpt-4o-mini", &usage_a).await;
    let q_b = simulate_settled_chat(&pool, &auth_ctx(user.clone(), t2.clone()), "gpt-4o-mini", &usage_b).await;

    let user = reload_user(&pool, user.id).await;
    assert_no_over_issue(&user);
    assert_eq!(user.used_quota, q_a + q_b, "user used should equal sum of actual charges");

    let t1 = Token::find_by_id(&pool, t1.id).await.unwrap().unwrap();
    let t2 = Token::find_by_id(&pool, t2.id).await.unwrap().unwrap();
    assert_eq!(t1.used_quota, q_a);
    assert_eq!(t2.used_quota, q_b);
    assert_eq!(sum_token_used(&pool, user.id).await, q_a + q_b);
    assert_eq!(sum_consume_logs(&pool, user.id).await, q_a + q_b);
}

#[tokio::test]
async fn multi_key_mixed_models_sequential() {
    let db = test_db().await;
    let pool = &db.pool;
    let user = insert_user(&pool, "u_mixed", 1_000_000).await;
    let t1 = insert_token(&pool, user.id, "sk-mix-a", "mix-a").await;
    let t2 = insert_token(&pool, user.id, "sk-mix-b", "mix-b").await;

    let cases = [
        (&t1, "gpt-4o-mini", Usage { prompt_tokens: 200, completion_tokens: 100, total_tokens: 300 }),
        (&t2, "deepseek-chat", Usage { prompt_tokens: 300, completion_tokens: 150, total_tokens: 450 }),
        (&t1, "qwen-plus", Usage { prompt_tokens: 80, completion_tokens: 120, total_tokens: 200 }),
        (&t2, "gpt-4o", Usage { prompt_tokens: 40, completion_tokens: 60, total_tokens: 100 }),
    ];

    let mut total = 0i64;
    for (tok, model, usage) in cases {
        let u = reload_user(&pool, user.id).await;
        let q = simulate_settled_chat(&pool, &auth_ctx(u, tok.clone()), model, &usage).await;
        total += q;
        let u = reload_user(&pool, user.id).await;
        assert_no_over_issue(&u);
    }

    let user = reload_user(&pool, user.id).await;
    assert_eq!(user.used_quota, total);
    assert_eq!(sum_token_used(&pool, user.id).await, total);
    assert_eq!(sum_consume_logs(&pool, user.id).await, total);
}

#[tokio::test]
async fn concurrent_reserve_prevents_over_issue() {
    let TestDb { pool, _dir } = test_db().await;
    let pool = Arc::new(pool);
    let _db_guard = _dir;
    let user = insert_user(&pool, "u_concurrent", 30_000).await;
    let t1 = insert_token(&pool, user.id, "sk-conc-a", "conc-a").await;
    let t2 = insert_token(&pool, user.id, "sk-conc-b", "conc-b").await;

    let chunk = 10_000i64;
    let tasks: Vec<_> = (0..8)
        .map(|i| {
            let pool = pool.clone();
            let user = user.clone();
            let token = if i % 2 == 0 { t1.clone() } else { t2.clone() };
            tokio::spawn(async move {
                let auth = auth_ctx(user, token);
                quota::reserve(&pool, &auth, chunk).await
            })
        })
        .collect();

    let mut ok = 0;
    let mut fail = 0;
    for t in tasks {
        match t.await.unwrap() {
            Ok(_) => ok += 1,
            Err(_) => fail += 1,
        }
    }

    assert_eq!(ok, 3, "exactly 3 reserves of 10k should succeed on 30k quota");
    assert_eq!(fail, 5, "remaining reserves must be rejected");

    let user = reload_user(&pool, user.id).await;
    assert_no_over_issue(&user);
    assert_eq!(user.used_quota, 30_000);
    assert_eq!(user.available_quota(), 0);
}

#[tokio::test]
async fn concurrent_multi_key_settle_no_over_issue() {
    let TestDb { pool, _dir } = test_db().await;
    let pool = Arc::new(pool);
    let _db_guard = _dir;
    let user = insert_user(&pool, "u_conc_settle", 200_000).await;
    let t1 = insert_token(&pool, user.id, "sk-cs-a", "cs-a").await;
    let t2 = insert_token(&pool, user.id, "sk-cs-b", "cs-b").await;

    let models = ["gpt-4o-mini", "deepseek-chat", "qwen-plus", "gpt-4o"];
    let tasks: Vec<_> = (0..20)
        .map(|i| {
            let pool = pool.clone();
            let user = user.clone();
            let token = if i % 2 == 0 { t1.clone() } else { t2.clone() };
            let model = models[i % models.len()];
            let usage = Usage {
                prompt_tokens: 50 + (i as u32 * 3),
                completion_tokens: 30 + (i as u32 * 2),
                total_tokens: 0,
            };
            tokio::spawn(async move {
                simulate_settled_chat(&pool, &auth_ctx(user, token), model, &usage).await
            })
        })
        .collect();

    let mut expected = 0i64;
    for t in tasks {
        expected += t.await.unwrap();
    }

    let user = reload_user(&pool, user.id).await;
    assert_no_over_issue(&user);
    assert_eq!(user.used_quota, expected);
    assert_eq!(sum_token_used(&pool, user.id).await, expected);
    assert_eq!(sum_consume_logs(&pool, user.id).await, expected);
}

#[tokio::test]
async fn reserve_release_does_not_leak_quota() {
    let db = test_db().await;
    let pool = &db.pool;
    let user = insert_user(&pool, "u_release", 50_000).await;
    let t1 = insert_token(&pool, user.id, "sk-rel-a", "rel-a").await;
    let t2 = insert_token(&pool, user.id, "sk-rel-b", "rel-b").await;

    for (tok, amt) in [(&t1, 8_000i64), (&t2, 12_000i64)] {
        let auth = auth_ctx(reload_user(&pool, user.id).await, tok.clone());
        let res = quota::reserve(&pool, &auth, amt).await.expect("reserve");
        quota::release(&pool, &auth, res).await.expect("release");
    }

    let user = reload_user(&pool, user.id).await;
    assert_eq!(user.used_quota, 0, "released pre-reserves must not leave used_quota");
    assert_no_over_issue(&user);
}

#[tokio::test]
async fn exhausted_user_rejected_on_both_keys() {
    let db = test_db().await;
    let pool = &db.pool;
    let user = insert_user(&pool, "u_exhaust", 5_000).await;
    let t1 = insert_token(&pool, user.id, "sk-ex-a", "ex-a").await;
    let t2 = insert_token(&pool, user.id, "sk-ex-b", "ex-b").await;

    let auth1 = auth_ctx(user.clone(), t1);
    quota::reserve(&pool, &auth1, 5_000).await.expect("first reserve ok");

    for tok in [t2] {
        let auth = auth_ctx(reload_user(&pool, user.id).await, tok);
        let err = quota::reserve(&pool, &auth, 100).await;
        assert!(err.is_err(), "second key must not bypass user quota");
    }

    let user = reload_user(&pool, user.id).await;
    assert_no_over_issue(&user);
    assert_eq!(user.used_quota, 5_000);
}

#[tokio::test]
async fn pre_consume_settle_delta_refund_no_over_issue() {
    let db = test_db().await;
    let pool = &db.pool;
    let user = insert_user(&pool, "u_delta", 100_000).await;
    let token = insert_token(&pool, user.id, "sk-delta", "delta").await;
    let auth = auth_ctx(user.clone(), token.clone());

    // Large pre (max_tokens high) but tiny actual → should refund delta
    let pre = billing::estimate_pre_consume(&pool, "gpt-4o", Some(4096))
        .await
        .expect("pre");
    assert!(pre > 100, "pre should be substantial for gpt-4o");

    let reservation = quota::reserve(&pool, &auth, pre).await.expect("reserve");
    let after_pre = reload_user(&pool, user.id).await;
    assert_eq!(after_pre.used_quota, pre);

    let tiny = Usage {
        prompt_tokens: 10,
        completion_tokens: 5,
        total_tokens: 15,
    };
    let actual = billing::calculate_quota(&pool, "gpt-4o", &tiny, None)
        .await
        .expect("calc");
    assert!(actual < pre, "actual should be less than pre for test");

    let ctx = SettleContext {
        auth: auth.clone(),
        channel_id: 1,
        model: "gpt-4o".into(),
        group: "default".into(),
        is_stream: false,
        ip: String::new(),
        request_id: "delta-test".into(),
        started: Instant::now(),
        user_reserved: reservation.user_amount,
    };
    settle_chat_usage(&pool, &ctx, &tiny, None)
        .await
        .expect("settle");

    let user = reload_user(&pool, user.id).await;
    assert_no_over_issue(&user);
    assert_eq!(user.used_quota, actual, "after refund delta user should pay actual only");

    let token = Token::find_by_id(&pool, token.id).await.unwrap().unwrap();
    assert_eq!(token.used_quota, actual);
}
