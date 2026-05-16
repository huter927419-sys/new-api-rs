---
name: usage-accounting
description: >-
  User-level quota settlement, per-token usage stats, consume logs, stream billing.
  Use when implementing billing, logs, or dashboard usage.
---

# Usage Accounting（用户额度 · 按 Key 统计）

> 表达式计费 [billing-expr](../billing-expr/SKILL.md) · 防护 [quota-protection](../quota-protection/SKILL.md) · 报表 [usage-reports](../usage-reports/SKILL.md)

## Requirements checklist

| 能力 | 状态 |
|------|------|
| 每次 relay 写 `logs`（user_id + token_id + channel_id） | ✅ |
| **用户** `users.used_quota` 原子更新 | ✅ |
| **Token** `tokens.used_quota` 仅统计 | ✅ |
| prompt / completion tokens | ✅ |
| 流式解析 upstream `usage` | ✅ |
| 预扣 + 差额结算 | ✅ `quota::reserve` → settle |
| 用户用量摘要 API | ✅ `GET /api/user/usage` |
| 用户消费日志 | ✅ `GET /api/user/logs` |

## 结算流程（Chat）

```
estimate_pre_consume (billing-expr 或 ratio，带上限 cap)
  → quota::reserve (User::try_reserve_quota)
  → upstream relay
  → settle_chat_usage:
       - 用户差额 (actual - user_reserved)
       - Token::touch_and_add_usage(actual)
       - ConsumeLog::record
```

失败 / 无 usage → `refund_pre_consume` 退还 `user_reserved`。

## `SettleContext`

```rust
// service/usage.rs
pub struct SettleContext {
    pub auth: AuthContext,
    pub user_reserved: i64,  // 用户预扣量
    // token_id 在 auth.token 内，用于 logs + 统计
}
```

## Data model — `logs`

- `user_id`, `token_id`, `channel_id`
- `username`, `token_name`
- `model_name`, `prompt_tokens`, `completion_tokens`, `quota`
- `log_type`：`2` = 消费，`6` = 退款
- `is_stream`, `use_time_secs`, `group_name`, `content`, `ip`, `request_id`

## Code map

| 模块 | 职责 |
|------|------|
| `service/quota.rs` | `reserve` / `release`（用户级） |
| `service/billing.rs` | `calculate_quota`, `estimate_pre_consume` |
| `service/usage.rs` | `settle_chat_usage`, `refund_pre_consume` |
| `model/log.rs` | `ConsumeLog::record` |
| `model/user.rs` | `try_reserve_quota`, `refund_reserved_quota` |
| `model/token.rs` | `touch_and_add_usage` |
| `relay/stream_usage.rs` | SSE `usage` 解析 + 流结束结算 |

## Stream

1. 请求 `stream: true`；OpenAI 兼容渠道设 `stream_options.include_usage: true`
2. `wrap_stream_with_billing` 透传 SSE，扫描 `data:` 行
3. 最后一帧含 `usage` → `settle_chat_usage`
4. 无 usage → 退款预扣

## Query API

```http
GET /api/user/usage
GET /api/user/logs?limit=20&offset=0
Authorization: Bearer <session_jwt>
```

`user/usage` 返回 `UserUsageSummary`（含 `available_quota`, `unlimited`）。

## 视频 Task

见 [video-task-relay](../video-task-relay/SKILL.md) — 同样 `quota::reserve`，轮询完成后差额结算。

## Reference (Go)

`service/quota.go`, `service/text_quota.go`, `model/log.go`
