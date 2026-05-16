# new-api-rs

Rust port of the [new-api](https://github.com/QuantumNous/new-api) architecture: OpenAI-compatible AI gateway with tokens, channels, and relay adapters.

## Layout

Mirrors Go **new-api** (`router` → `controller` → `service` → `model`, plus `relay/channel`). Agent skills live in `.agents/skills/` (mapped from the Go repo’s conventions).

## Quick start

```bash
cd /Users/wanglei/projects/new-api-rs
cp .env.example .env
cargo run
```

- Health: `GET http://localhost:3000/api/status`
- Create token (MVP, root user): `POST http://localhost:3000/api/token`  
  `{"name":"dev","remain_quota":1000000,"unlimited_quota":false}`
- Relay: `POST http://localhost:3000/v1/chat/completions` with `Authorization: Bearer sk-...`

Update the seeded channel’s `key` and `base_url` in SQLite (`channels` table) or add channels via future admin APIs.

## Skills

完整索引：**[`.agents/skills/README.md`](.agents/skills/README.md)**

| 分类 | Skills |
|------|--------|
| 基础设施 | `rust-architecture`, `json-serde`, `database-compat`, `error-handling`, `app-bootstrap`, `i18n-backend` |
| 认证 | `auth-session`, `token-management` |
| 中继 | `api-router`, `relay-chat`, `relay-dto`, `channel-routing`, `channel-adaptor`, `domestic-channels` |
| 计费/多媒体 | `usage-accounting`, `billing-expr`, `video-task-relay` |

规范总览：`AGENTS.md` / `CLAUDE.md`。

## Status

- [x] Axum server, SQLx SQLite, migrations, seed data
- [x] **Login** (`POST /api/login`) + session JWT for dashboard APIs
- [x] Token auth + chat relay (stream usage settlement)
- [x] **Per-user usage**: `logs` table + `users.used_quota` + `tokens.remain_quota`
- [x] **Domestic channel types** (DeepSeek, Ali, Zhipu, Moonshot, SiliconFlow…) via OpenAI-compat adaptor
- [x] **Video task skeleton** (`POST/GET /v1/videos`, pre-consume + task record)
- [x] Usage APIs: `GET /api/user/usage`, `GET /api/user/logs`
- [ ] Full upstream video polling (Kling/Jimeng/Sora)
- [ ] Dedicated adaptors (Baidu/Xunfei non-compat)
- [ ] MySQL / PostgreSQL pools, Redis, billing expressions
- [ ] Frontend (reuse `new-api/web` or separate)

## Auth flows

```bash
# 1. Login (default root / password)
curl -X POST http://127.0.0.1:3000/api/login -H 'Content-Type: application/json' \
  -d '{"username":"root","password":"password"}'

# 2. Create API token (session JWT)
curl -X POST http://127.0.0.1:3000/api/token -H "Authorization: Bearer <jwt>" \
  -H 'Content-Type: application/json' -d '{"name":"dev","remain_quota":1000000}'

# 3. Relay with API key
curl http://127.0.0.1:3000/v1/chat/completions -H "Authorization: Bearer sk-..." ...

# 4. User usage
curl http://127.0.0.1:3000/api/user/usage -H "Authorization: Bearer <jwt>"
```

## Reference

Go implementation: `/Users/wanglei/projects/new-api`
