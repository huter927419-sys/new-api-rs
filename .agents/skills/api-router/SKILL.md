---
name: api-router
description: >-
  HTTP route groups: relay, dashboard API, video, health, reports. Middleware
  layers including rate limit. Use when adding endpoints.
---

# API Router

## 入口

`router/mod.rs::build_router` 合并 relay + video + `/api` + health。

## Relay（API Key + 限流）

| 方法 | 路径 | Handler |
|------|------|---------|
| GET | `/v1/models` | `relay::list_models` |
| POST | `/v1/chat/completions` | `relay::chat_completions` |

`router/relay.rs` — layers: `token_auth` → `relay_rate_limit`

## Video（API Key + 限流）

| 方法 | 路径 |
|------|------|
| POST | `/v1/videos`, `/v1/video/generations` |
| GET | `/v1/videos/{task_id}`, `/v1/video/generations/{task_id}` |

`router/video.rs`

## 管理 API `/api`（Session JWT）

| 方法 | 路径 | Handler |
|------|------|---------|
| POST | `/api/login` | `auth::login` |
| POST/GET | `/api/token` | 创建 / 列表 Key |
| DELETE | `/api/token/{id}` | 禁用 Key |
| GET | `/api/user/usage` | 用量摘要 |
| GET | `/api/user/logs` | 消费日志 |
| GET | `/api/user/usage/report` | 用户报表 |
| GET | `/api/admin/usage/by-model` | Admin 按模型 |
| GET | `/api/admin/usage/by-user` | Admin 按用户 |

## 健康检查

`GET /api/status` — `controller/health.rs`

## AppState

```rust
pub struct AppState {
    pub pool: DbPool,           // sqlx AnyPool
    pub db_kind: DatabaseKind,
    pub relay_rate_limit: RelayRateLimitConfig,
}
```

## 添加路由 checklist

1. Handler → `controller/`
2. 注册 → `router/*.rs`
3. 选对鉴权：JWT vs API Key
4. Relay/Video → 挂 `relay_rate_limit`
5. 更新本 skill + [usage-reports](../usage-reports/SKILL.md)（若报表相关）

## Reference (Go)

`router/main.go`, `router/api-router.go`
