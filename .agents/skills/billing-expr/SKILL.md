---
name: billing-expr
description: >-
  Expression-based billing (evalexpr port of new-api billingexpr). tier(), p/c
  variables, quota conversion. Use when adding models or changing settle logic.
---

# Billing Expression System

> 结算入口 [usage-accounting](../usage-accounting/SKILL.md) · Go 设计文档：`new-api/pkg/billingexpr/expr.md`

## Status

**Implemented** — `src/pkg/billingexpr/`

## 架构

```
model_billing_exprs (DB)
  → service/billing.rs::calculate_quota
  → pkg/billingexpr::{build_token_params, compute_tiered_quota, run_expr}
  → usage / video task settle
```

无表达式时 fallback `model_ratios` 倍率表。

## 表达式语言（MVP）

| 变量 | 含义 |
|------|------|
| `p`, `c` | prompt / completion tokens |
| `len`, `cr`, `cc`, `img`, … | 扩展 token 类（normalize 自动排除） |

| 函数 | 说明 |
|------|------|
| `tier(name, expr)` | 记录档位并返回 cost |
| `param(path)` | 请求 body JSON 路径 |
| `header(key)` | 请求头 |
| `max`, `min`, `abs`, `ceil`, `floor` | 数学 |

## Quota 转换

```
quota = cost / 1_000_000 * DEFAULT_QUOTA_PER_UNIT * group_ratio
DEFAULT_QUOTA_PER_UNIT = 500_000
```

固定价示例（视频）：

```sql
-- migrations/003: sora-2 → tier("video", 100000) → 50_000 quota
```

## 种子表达式

`migrations/003_billing_expr_reports.sql` — gpt-4o, deepseek-chat, ERNIE-4.0, sora-2 等。

## Code map

| 文件 | 职责 |
|------|------|
| `pkg/billingexpr/run.rs` | evalexpr 求值 + 内置函数 |
| `pkg/billingexpr/normalize.rs` | p/c 子类排除 |
| `pkg/billingexpr/settle.rs` | `compute_tiered_quota` |
| `pkg/billingexpr/compile.rs` | 表达式 cache |
| `model/billing_expr.rs` | DB 读写 |
| `service/billing.rs` | 优先 expr，fallback ratio |

## 测试

```bash
cargo test pkg::billingexpr
```

## 修改 checklist

- [ ] 新模型定价 → `INSERT INTO model_billing_exprs`
- [ ] 新内置函数 → `run.rs` + 单元测试
- [ ] 复杂语法差异对照 Go expr-lang

## Reference (Go)

`pkg/billingexpr/expr.md`, `pkg/billingexpr/billingexpr_test.go`
