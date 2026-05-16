---
name: app-bootstrap
description: >-
  Startup: AnyPool, migrations, seed, rate-limit config, Axum server. Use when
  changing init or deployment env vars.
---

# Application Bootstrap

## 启动顺序

1. `dotenvy::dotenv()`
2. `tracing_subscriber`
3. `setting::Config::from_env()`
4. `build_app` → `router::build_router`
5. `TcpListener::bind(LISTEN)` + `axum::serve`

## `build_app` (`lib.rs`)

1. `database_kind(DATABASE_URL)`
2. `model::connect` — `sqlx::AnyPool` + `install_default_drivers()`
3. `model::migrate`
4. `model::seed_if_empty`
5. `AppState { pool, db_kind, relay_rate_limit }`

## 环境变量

| 变量 | 默认 | 说明 |
|------|------|------|
| `LISTEN` | `127.0.0.1:3000` | 监听 |
| `DATABASE_URL` | `sqlite:data.db?mode=rwc` | 亦支持 `mysql://`, `postgres://` |
| `SESSION_SECRET` | dev 默认 | JWT |
| `RELAY_RATE_LIMIT_ENABLED` | `true` | 限流开关 |
| `RELAY_RATE_LIMIT_RPM` | `60` | 每 Key/分钟 |
| `RELAY_IP_RATE_LIMIT_RPM` | `120` | 每 IP/分钟 |
| `MAX_PRE_CONSUME_QUOTA` | `500000` | 单次预扣上限 |

## 迁移

| 文件 | 内容 |
|------|------|
| `001_init.sql` | users, tokens, channels, logs |
| `002_usage_tasks_domestic.sql` | logs 扩展, tasks, model_ratios |
| `003_billing_expr_reports.sql` | model_billing_exprs, 报表索引 |
| `004_user_centric_tokens.sql` | 清零 token 独立额度（用户级计费） |

## 种子

- `root` / `password`，`quota=100000000`，`role=100`
- 渠道占位：OpenAI, DeepSeek, Ali, Zhipu, Moonshot, SiliconFlow, **Baidu**, **Xunfei**

生产务必改密码与 `SESSION_SECRET`。

## Reference (Go)

`main.go` — `InitResources()`
