# new-api-rs

A Rust implementation of the [new-api](https://github.com/QuantumNous/new-api) AI gateway architecture. It exposes an **OpenAI-compatible HTTP API**, routes requests to upstream providers through pluggable channel adaptors, and enforces **user-level quota**, billing, and usage accounting.

Built for operators who want a unified API front door for many LLM and video providers, with per-model pricing, consumption logs, and abuse protection.

---

## Features

### Gateway & relay

- **OpenAI-compatible endpoints**: `GET /v1/models`, `POST /v1/chat/completions` (JSON and SSE streaming)
- **Channel routing** by user group and model name, with weighted channel selection
- **Provider adaptors**: OpenAI, OpenAI-compatible domestic APIs, Baidu ERNIE (OAuth + SSE), iFlytek Spark (WebSocket + SSE)
- **Video tasks**: `POST/GET /v1/videos` and `/v1/video/generations` with async polling and idempotent settlement

### Auth & tokens

- **Dashboard session**: `POST /api/login` → JWT for management APIs
- **API keys**: multiple keys per user (`POST/GET/DELETE /api/token`)
- **User-centric quota**: all keys under one user share a single balance (`users.quota` / `users.used_quota`); per-key `used_quota` is statistics only

### Billing & usage

- **Expression-based billing** (`billing-expr`) via [evalexpr](https://github.com/ISibboI/evalexpr) — tiered pricing, token variables (`p`, `c`, cache fields), request-body helpers (`param()`)
- **Ratio fallback** (`model_ratios`) when no expression is configured
- **Pre-consume + settle**: reserve quota before upstream relay, adjust delta after real usage
- **Consume logs** with prompt/completion tokens, model, channel, stream flag, IP, request id
- **Usage reports**: daily aggregates by user and by model (SQLite / MySQL / PostgreSQL via `AnyPool`)

### Protection

- **Atomic user quota reservation** (SQL `UPDATE … WHERE used_quota + ? <= quota`)
- **Rate limiting**: per-token and per-IP RPM (in-process; configurable via env)
- **Pre-consume cap** (`MAX_PRE_CONSUME_QUOTA`) to limit single-request holds
- **Upstream failure rollback** (`quota::release`)

---

## Architecture

Layered design aligned with the Go **new-api** codebase:

```
router/       → HTTP routing (API, relay, video)
controller/   → Request handlers
service/      → Business logic (auth, billing, quota, usage, tasks)
model/        → GORM-style data access (SQLx)
relay/        → Upstream proxy and channel adaptors
  channel/    → Provider-specific implementations
middleware/   → Session auth, API-key auth, rate limits
pkg/          → Shared packages (billingexpr)
```

Agent skills for contributors live under [`.agents/skills/`](.agents/skills/README.md).

---

## Tech stack

| Layer | Choice |
|-------|--------|
| Language | Rust 1.75+ |
| HTTP | Axum 0.8, Tower |
| Database | SQLx `AnyPool` — SQLite, MySQL, PostgreSQL |
| Migrations | `sqlx migrate` (`migrations/`) |
| Auth | JWT (dashboard), SHA-256 API keys |
| Billing expressions | evalexpr |
| Async runtime | Tokio |

---

## Quick start

### Prerequisites

- Rust toolchain (`rustup`)
- Optional: upstream API keys for channels you enable

### Run locally

```bash
git clone git@github.com:huter927419-sys/new-api-rs.git
cd new-api-rs
cp .env.example .env
cargo run
```

Server listens on **`http://127.0.0.1:3000`** by default.

First boot runs migrations and seeds:

- User `root` / password `password` (change in production)
- Placeholder channels (OpenAI, DeepSeek, DashScope, GLM, Moonshot, Baidu, Xunfei, …)

Configure real upstream credentials in the `channels` table (`key`, `base_url`).

### Health check

```bash
curl http://127.0.0.1:3000/api/status
```

---

## Configuration

Environment variables (see [`.env.example`](.env.example)):

| Variable | Default | Description |
|----------|---------|-------------|
| `LISTEN` | `127.0.0.1:3000` | Bind address |
| `DATABASE_URL` | `sqlite:data.db?mode=rwc` | SQLite, MySQL, or Postgres URL |
| `SESSION_SECRET` | (dev default) | JWT signing secret |
| `RELAY_RATE_LIMIT_ENABLED` | `true` | Enable relay/video rate limits |
| `RELAY_RATE_LIMIT_RPM` | `60` | Max requests per API key per minute |
| `RELAY_IP_RATE_LIMIT_RPM` | `120` | Max requests per client IP per minute |
| `MAX_PRE_CONSUME_QUOTA` | `500000` | Upper bound for pre-consume reservation |

---

## API overview

### Authentication flows

```bash
# 1. Dashboard login
curl -X POST http://127.0.0.1:3000/api/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"root","password":"password"}'

# 2. Create API key (session JWT)
curl -X POST http://127.0.0.1:3000/api/token \
  -H "Authorization: Bearer <jwt>" \
  -H 'Content-Type: application/json' \
  -d '{"name":"dev"}'

# 3. Chat completion (API key)
curl http://127.0.0.1:3000/v1/chat/completions \
  -H "Authorization: Bearer sk-..." \
  -H 'Content-Type: application/json' \
  -d '{"model":"gpt-4o-mini","messages":[{"role":"user","content":"Hello"}]}'

# 4. User usage summary
curl http://127.0.0.1:3000/api/user/usage \
  -H "Authorization: Bearer <jwt>"
```

### Management & reports (session JWT)

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/api/login` | Issue session token |
| `POST` | `/api/token` | Create API key |
| `GET` | `/api/token` | List keys for current user |
| `DELETE` | `/api/token/{id}` | Disable a key |
| `GET` | `/api/user/usage` | Quota snapshot + logged usage |
| `GET` | `/api/user/logs` | Consumption logs |
| `GET` | `/api/user/usage/report` | Daily usage report (current user) |
| `GET` | `/api/admin/usage/by-model` | Admin: usage by model |
| `GET` | `/api/admin/usage/by-user` | Admin: usage by user |

### Relay & video (API key)

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/v1/models` | List models from enabled channels |
| `POST` | `/v1/chat/completions` | Chat (stream supported) |
| `POST` | `/v1/videos` | Submit video generation task |
| `GET` | `/v1/videos/{task_id}` | Poll task status |

---

## Quota & billing model

1. **Account balance** lives on the **user** record, not on individual API keys.
2. Before relay: `estimate_pre_consume(model)` → `User::try_reserve_quota` (atomic).
3. After upstream response: `calculate_quota(model, usage)` → adjust user delta (charge or refund) → record log → increment key `used_quota` for stats.
4. Pricing priority: **`model_billing_exprs`** (expression mode) → **`model_ratios`** (token ratios or fixed price).

Example expression (seed data):

```sql
-- gpt-4o-mini: tier("base", p * 0.075 + c * 0.3)
-- sora-2:       tier("video", 100000)  -- fixed cost per job
```

See [`.agents/skills/billing-expr/SKILL.md`](.agents/skills/billing-expr/SKILL.md) and [`.agents/skills/quota-protection/SKILL.md`](.agents/skills/quota-protection/SKILL.md).

---

## Development

```bash
# Run tests
cargo test

# Multi-token / multi-model quota integration tests
cargo test --test quota_multi_token

# Release build
cargo build --release
```

Project conventions: [`AGENTS.md`](AGENTS.md), [`CLAUDE.md`](CLAUDE.md).

---

## Project status

**Implemented**

- [x] Axum server, SQLx migrations, seed data
- [x] Session login + API-key auth
- [x] User-level quota with atomic pre-consume and settlement
- [x] Multi-key CRUD per user
- [x] Chat relay with streaming usage settlement
- [x] Baidu / Xunfei dedicated adaptors + OpenAI-compat channels
- [x] Video task submit, background poll, terminal settlement
- [x] Expression billing + ratio fallback
- [x] Usage logs and admin/user reports (SQLite / MySQL / Postgres SQL)
- [x] Relay rate limiting and pre-consume caps

**Planned / partial**

- [ ] Admin UI and channel management APIs
- [ ] Redis-backed global rate limits and cache
- [ ] Full parity with Go new-api provider matrix
- [ ] User top-up / billing dashboard
- [ ] Frontend (reuse [new-api/web](https://github.com/QuantumNous/new-api/tree/main/web) or standalone)

---

## Relationship to new-api (Go)

This repository is a **Rust reimplementation** that follows the same layering and conventions as [QuantumNous/new-api](https://github.com/QuantumNous/new-api). It is suitable for experimentation, lower memory footprints, and gradual feature parity — not a drop-in replacement for every Go provider yet.

---

## License

MIT — see [LICENSE](LICENSE) if present, or package metadata in `Cargo.toml`.
