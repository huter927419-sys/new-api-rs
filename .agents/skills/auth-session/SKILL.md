---
name: auth-session
description: >-
  User login, session JWT, API key (Bearer sk-...) auth, user quota gate at
  login. Use when adding protected routes or middleware.
---

# Auth & Session

> Token 模型 [token-management](../token-management/SKILL.md) · 限流 [quota-protection](../quota-protection/SKILL.md)

## 两种鉴权

| 方式 | Header | 中间件 | 用途 |
|------|--------|--------|------|
| **Session JWT** | `Authorization: Bearer <jwt>` | `require_session` | `/api/*` 管理 |
| **API Key** | `Authorization: Bearer sk-...` | `token_auth` | `/v1/*` relay |

Relay 路由额外挂 [quota-protection](../quota-protection/SKILL.md) 的 `relay_rate_limit`（鉴权之后）。

## 登录

```http
POST /api/login
{"username":"root","password":"password"}
```

→ `service/auth.rs::login` → JWT（7 天，`SESSION_SECRET`）

## API Key 鉴权 `authenticate_api_key`

1. `Token::find_by_key` — status=1
2. Key 未过期（`expired_time`）
3. `User::get_by_id` — status=1
4. **用户额度**：非无限账户且 `available_quota <= 0` → 拒绝

注入 `RelayContext { auth: AuthContext { token, user }, group }`。

`group`：`token.group_name` 非空优先，否则 `user.group_name`。

## Session 鉴权

`require_session` → `SessionUser { user_id, username }`

Admin 接口额外检查 `user.role >= 10`（如报表 admin 路由）。

## 中间件顺序（Relay）

```rust
.layer(relay_rate_limit)  // 需 RelayContext，在 token_auth 之后执行
.layer(token_auth)
```

## 受保护路由

```rust
// 管理 API — JWT
.route("/token", post(...).get(...))
.route("/token/{id}", delete(...))
.layer(require_session)

// Relay — API Key + 限流
.route("/v1/chat/completions", post(...))
.layer(relay_rate_limit)
.layer(token_auth)
```

## 扩展清单

- [ ] Refresh token
- [ ] OAuth / WebAuthn
- [ ] IP 白名单 per token

## Reference (Go)

`middleware/auth.go`, `controller/user.go`
