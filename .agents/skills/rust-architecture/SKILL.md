---
name: rust-architecture
description: >-
  Map new-api Go modules to new-api-rs Rust modules. Use when adding features,
  onboarding, or deciding where code belongs in the Rust port.
---

# Rust Architecture (from new-api)

> 完整 skill 列表见 [../README.md](../README.md)

## Module mapping

| Go (new-api) | Rust (new-api-rs) |
|--------------|-------------------|
| `router/` | `src/router/` |
| `controller/` | `src/controller/` |
| `service/` | `src/service/` |
| `model/` | `src/model/` |
| `relay/` | `src/relay/` |
| `relay/channel/*` | `src/relay/channel/*` |
| `middleware/` | `src/middleware/` |
| `setting/` | `src/setting/` |
| `common/` | `src/common/` |
| `constant/` | `src/constant/` |
| `dto/` | `src/dto/` |
| `types/` | `src/types/` |
| `i18n/` | `src/i18n/` |
| `oauth/` | 未实现 — 见 [auth-session](../auth-session/SKILL.md) |
| `pkg/billingexpr` | 规划中 — 见 [billing-expr](../billing-expr/SKILL.md) |
| `web/` | 外部 — 复用 new-api 前端 |

## Chat relay 请求流

1. [api-router](../api-router/SKILL.md) — `/v1/chat/completions`
2. [auth-session](../auth-session/SKILL.md) — `token_auth` → `RelayContext`
3. [relay-chat](../relay-chat/SKILL.md) — `controller/relay`
4. [channel-routing](../channel-routing/SKILL.md) — `select_channel`
5. [channel-adaptor](../channel-adaptor/SKILL.md) — `get_adaptor` → `openai_compat`
6. [usage-accounting](../usage-accounting/SKILL.md) — 结算 + logs

## 添加功能 checklist

1. DTO → `dto/`
2. 持久化 → `model/` + migration
3. 业务 → `service/`
4. Handler → `controller/`
5. 路由 → `router/`
6. 更新对应 **skill** + [README](../README.md)

## 分层规则

- Controller：解析 HTTP、调用 service、返回响应
- Service：业务编排，不直接构造 Axum 类型
- Model：SQLx 访问与实体
- Relay：上游协议，不含用户鉴权逻辑
