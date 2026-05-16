---
name: token-management
description: >-
  User-centric API key management: multiple sk- keys per user, shared user
  quota pool, list/disable tokens. Use when extending token CRUD or quota policy.
---

# Token Management（用户统一额度 · 多 Key）

> 配额扣费见 [usage-accounting](../usage-accounting/SKILL.md) · 防护见 [quota-protection](../quota-protection/SKILL.md) · 鉴权见 [auth-session](../auth-session/SKILL.md)

## 设计原则

- **一个用户 = 一个额度池**（`users.quota` / `users.used_quota`）
- **Token 只是 API Key**（鉴权 + 按 Key 统计 `tokens.used_quota`）
- 同一用户可创建 **多个 Token**，共享用户余额
- `tokens.remain_quota` / `tokens.unlimited_quota` **已废弃**（迁移 `004` 清零），勿再用于计费

## 数据模型

### `users`（额度真相源）

| 字段 | 含义 |
|------|------|
| `quota` | 用户总额度；`<= 0` 表示**无限账户** |
| `used_quota` | 已用额度（所有 Key 共享） |

### `tokens`（API Key）

| 字段 | 含义 |
|------|------|
| `user_id` | 所属用户 |
| `key` | `sk-` + UUID，Bearer 鉴权 |
| `name` | 备注名 |
| `group_name` | 渠道分组（空则继承 user） |
| `expired_time` | `-1` = 永不过期 |
| `status` | `1` 启用 / `0` 禁用 |
| `used_quota` | **仅统计**该 Key 累计消耗，不参与限流 |

## HTTP API（Session JWT）

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/token` | 创建 Key |
| GET | `/api/token` | 列出当前用户全部 Key + `user_quota` 快照 |
| DELETE | `/api/token/{id}` | 禁用 Key（软删除 `status=0`） |

### 创建

```http
POST /api/token
Authorization: Bearer <session_jwt>
Content-Type: application/json

{"name":"prod","group":"default","expired_time":-1}
```

- **不再**接受 `remain_quota` / `unlimited_quota`（额度在用户层）
- 用户余额为 0 且非无限账户 → 拒绝创建
- 普通用户最多 **50** 个活跃 Key（`role >= 10` admin 除外）

### 响应字段 `TokenView`

```json
{
  "id": 1,
  "name": "prod",
  "key": "sk-...",
  "group": "default",
  "status": 1,
  "expired_time": -1,
  "used_quota": 0,
  "user_quota": {
    "quota_limit": 100000000,
    "used_quota": 1234,
    "available_quota": 999998766,
    "unlimited": false
  }
}
```

`available_quota: -1` 表示无限账户。

## Code map

| 文件 | 职责 |
|------|------|
| `service/token.rs` | 创建 / 列表 / 禁用；`MAX_TOKENS_PER_USER` |
| `model/token.rs` | `create_for_user`, `list_by_user`, `touch_and_add_usage`, `disable` |
| `model/user.rs` | `quota_snapshot`, `available_quota`, `is_quota_unlimited` |
| `controller/token.rs` | HTTP handlers |
| `dto/api.rs` | `CreateTokenRequest`, `TokenView`, `TokenListResponse` |

## 与 relay 的关系

1. `token_auth` → `authenticate_api_key` 校验 Key 有效 + 用户有余额
2. `quota::reserve` → **仅** `User::try_reserve_quota`（原子 SQL）
3. 结算 → 调整用户差额 + `Token::touch_and_add_usage` 记 Key 统计
4. `logs.token_id` / `logs.token_name` 保留，便于按 Key 审计

## 扩展清单

- [ ] `POST /api/token/{id}/rotate` 轮换 Key
- [ ] IP 白名单 `allow_ips`
- [ ] 模型限制 `model_limits`
- [ ] Admin：`PUT /api/admin/user/{id}/quota` 充值

## Reference (Go)

`model/token.go`（Go 版仍保留 per-token remain；Rust 版 intentionally user-centric）
