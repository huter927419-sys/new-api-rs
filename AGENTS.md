# AGENTS.md — Project Conventions for new-api-rs

## Overview

Rust reimplementation of the [new-api](https://github.com/QuantumNous/new-api) AI gateway: OpenAI-compatible relay, **user-centric multi-token auth**, channel routing, billing-expr, usage reports, quota protection, domestic adaptors (Baidu/Xunfei), video task relay.

**Skill 文档目录**：`.agents/skills/` — 完整索引见 [`.agents/skills/README.md`](.agents/skills/README.md)。

## Tech Stack

- **Backend**: Rust 1.75+, Axum, Tokio
- **Database**: SQLite / MySQL / PostgreSQL via SQLx `AnyPool`
- **Cache**: In-memory (MVP); Redis planned
- **HTTP client**: reqwest

## Architecture

Layered: **Router → Controller → Service → Model**, plus **Relay**.

```
src/router/       — relay, api, video routes
src/controller/   — handlers
src/service/      — auth, billing, quota, usage, report, token, task
src/model/        — SQLx entities
src/pkg/          — billingexpr
src/relay/        — adaptors + SSE stream usage
src/middleware/   — token_auth, session_auth, rate_limit
```

## Skill Index（按功能域）

### 基础设施

| Skill | 说明 |
|-------|------|
| [rust-architecture](.agents/skills/rust-architecture/SKILL.md) | 模块映射、分层 |
| [json-serde](.agents/skills/json-serde/SKILL.md) | JSON 规范 Rule 1 |
| [database-compat](.agents/skills/database-compat/SKILL.md) | 三库 / 迁移 Rule 2 |
| [error-handling](.agents/skills/error-handling/SKILL.md) | AppError |
| [app-bootstrap](.agents/skills/app-bootstrap/SKILL.md) | 启动、配置、种子 |
| [i18n-backend](.agents/skills/i18n-backend/SKILL.md) | 后端 en/zh |

### 认证 & 令牌

| Skill | 说明 |
|-------|------|
| [auth-session](.agents/skills/auth-session/SKILL.md) | 登录 JWT + API Key |
| [token-management](.agents/skills/token-management/SKILL.md) | 用户统一额度 · 多 Key CRUD |
| [quota-protection](.agents/skills/quota-protection/SKILL.md) | 原子预扣、限流、防超额 |

### 中继 & 渠道

| Skill | 说明 |
|-------|------|
| [api-router](.agents/skills/api-router/SKILL.md) | 路由表 |
| [relay-chat](.agents/skills/relay-chat/SKILL.md) | Chat Completions |
| [relay-dto](.agents/skills/relay-dto/SKILL.md) | DTO 零值 Rule 5 |
| [channel-routing](.agents/skills/channel-routing/SKILL.md) | 分组选渠道 |
| [channel-adaptor](.agents/skills/channel-adaptor/SKILL.md) | 上游适配 Rule 4 |
| [domestic-channels](.agents/skills/domestic-channels/SKILL.md) | 国内模型 |

### 计费 & 多媒体

| Skill | 说明 |
|-------|------|
| [usage-accounting](.agents/skills/usage-accounting/SKILL.md) | 用户额度结算 · Key 统计 |
| [billing-expr](.agents/skills/billing-expr/SKILL.md) | 表达式计费（已实现） |
| [usage-reports](.agents/skills/usage-reports/SKILL.md) | 按用户/模型/日报表 |
| [video-task-relay](.agents/skills/video-task-relay/SKILL.md) | 视频 POST+轮询+结算 |

## Rules (summary)

1. **JSON** — `common::json::*` in business code
2. **DB** — cross-DB migrations in `migrations/`
3. **Errors** — `AppResult<T>` + `AppError`
4. **Channels** — register in `get_adaptor`, document stream support
5. **Relay DTOs** — `Option<T>` for optional scalars
6. **Billing** — read `billing-expr` skill before expression pricing
