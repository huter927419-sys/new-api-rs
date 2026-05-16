---
name: quota-protection
description: >-
  Anti-abuse quota protection: atomic user-level reserve, rate limiting,
  pre-consume caps, token creation limits. Use when hardening relay or billing.
---

# Quota Protection（防超额 / 防滥用）

> 额度模型见 [token-management](../token-management/SKILL.md) · 结算见 [usage-accounting](../usage-accounting/SKILL.md)

## 防护层次

| 层级 | 机制 | 代码 |
|------|------|------|
| 鉴权入口 | Key 过期 / 禁用；用户 `available_quota <= 0` 拒绝 | `service/auth.rs` |
| 预检 | `billing::pre_check_user_quota` | `service/billing.rs` |
| 原子预扣 | `User::try_reserve_quota`（`rows_affected > 0`） | `model/user.rs` |
| 单次上限 | `MAX_PRE_CONSUME_QUOTA`  cap 预扣估算 | `setting/mod.rs` |
| 限流 | Token RPM + IP RPM（内存固定窗口） | `middleware/rate_limit.rs` |
| Token 数量 | 每用户最多 50 活跃 Key | `service/token.rs` |
| 失败回滚 | 上游失败 `quota::release` | `service/quota.rs` |

## 用户级原子预扣

```sql
UPDATE users SET used_quota = used_quota + ?
WHERE id = ? AND (quota <= 0 OR used_quota + ? <= quota)
```

- `quota <= 0`：无限账户，跳过预扣
- 失败时必须检查 `rows_affected`，不可静默成功

统一入口：

```rust
// service/quota.rs
quota::reserve(pool, &auth, amount).await?;   // 请求前
quota::release(pool, &auth, reservation).await?;  // 上游失败
```

**不再**对 `tokens.remain_quota` 做预扣。

## 限流（Relay / Video）

中间件：`middleware/rate_limit::relay_rate_limit`

挂载顺序（`router/relay.rs`, `router/video.rs`）：

```rust
.layer(relay_rate_limit)  // 内层，鉴权后执行
.layer(token_auth)        // 外层，先执行
```

| 环境变量 | 默认 | 说明 |
|----------|------|------|
| `RELAY_RATE_LIMIT_ENABLED` | `true` | 开关 |
| `RELAY_RATE_LIMIT_RPM` | `60` | 每 Token 每分钟 |
| `RELAY_IP_RATE_LIMIT_RPM` | `120` | 每 IP 每分钟 |

超限 → `429 Too Many Requests`（`AppError::TooManyRequests`）

实现：`common/rate_limit.rs`（进程内；多实例部署各算各的）

## 预扣上限

```bash
MAX_PRE_CONSUME_QUOTA=500000   # 默认
```

`billing::estimate_pre_consume` 结果 clamp 到 `[100, cap]`，防止 `max_tokens` 过大导致预扣失控。

## 结算差额

预扣 `pre`、实际 `actual`：

- 用户：`actual - pre` 追加预扣或退款（`User::try_reserve_quota` / `refund_reserved_quota`）
- Token：仅 `touch_and_add_usage(actual)` 统计

流式无 usage → `refund_pre_consume` 全额退还用户预扣。

## 修改 checklist

- [ ] 新增 relay 路由 → 挂 `token_auth` + `relay_rate_limit`
- [ ] 新增异步扣费路径 → 必须走 `quota::reserve` / `release`
- [ ] 禁止恢复 per-token `remain_quota` 限流（除非产品明确要求）

## Reference (Go)

`middleware/model-rate-limit.go`, `service/quota.go`
