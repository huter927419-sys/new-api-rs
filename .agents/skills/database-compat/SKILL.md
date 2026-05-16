---
name: database-compat
description: >-
  SQLite, MySQL, and PostgreSQL compatibility for new-api-rs. Maps new-api Rule 2.
  Use when writing migrations, queries, or schema changes.
---

# Database Compatibility

## Drivers

`DATABASE_URL` 示例：

- SQLite: `sqlite:data.db?mode=rwc` 或 `sqlite:///path?mode=rwc`
- MySQL: `mysql://user:pass@host/db`
- PostgreSQL: `postgres://user:pass@host/db`

连接：`model::connect` → `sqlx::AnyPool`，启动时 `sqlx::any::install_default_drivers()`。

类型检测：`setting::database_kind()` → `AppState.db_kind`（报表按日聚合用）

## 表结构（当前迁移）

| 表 | 用途 | 迁移 |
|----|------|------|
| `users` | 登录用户、quota | 001 |
| `tokens` | API Key（额度在用户层；`remain_quota` 废弃） | 001, 004 |
| `channels` | 上游渠道 | 001 |
| `options` | KV 配置 | 001 |
| `logs` | 消费日志 | 001 + 002 扩展列 |
| `tasks` | 视频/异步任务 | 002 |
| `model_ratios` | 模型倍率 fallback | 002 |
| `model_billing_exprs` | 表达式计费 | 003 |

## 迁移规则

- 文件：`migrations/*.sql`，按序号执行
- SQLite 扩展列用 `ALTER TABLE ... ADD COLUMN`
- JSON 存 `TEXT`，避免 JSONB
- 保留字列：`group_name`（不用 SQL `group`）

## 查询

- 优先 `sqlx::query_as`
- 三库分支时用 `setting::DatabaseKind`

## 本地开发

```bash
DATABASE_URL=sqlite:data.db?mode=rwc cargo run
```

## Reference (Go)

`model/main.go` — GORM 三库兼容模式
