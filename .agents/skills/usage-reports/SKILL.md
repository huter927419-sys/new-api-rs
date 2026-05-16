---
name: usage-reports
description: >-
  Usage aggregation APIs by user, model, and day. Cross-DB date bucketing for
  SQLite, MySQL, PostgreSQL. Use when adding dashboards or admin reports.
---

# Usage Reports（用量报表）

> 数据来源 [usage-accounting](../usage-accounting/SKILL.md) · 数据库 [database-compat](../database-compat/SKILL.md)

## API

| 方法 | 路径 | 鉴权 | 说明 |
|------|------|------|------|
| GET | `/api/user/usage/report?start=&end=` | JWT | 当前用户：按模型 + 按日 |
| GET | `/api/admin/usage/by-model?start=&end=&limit=` | JWT, role≥10 | 全站按模型 |
| GET | `/api/admin/usage/by-user?start=&end=&limit=` | JWT, role≥10 | 全站按用户 |

`start=0` 时默认最近 30 天。仅统计 `log_type = 2`（消费）。

### 用户报表响应

```json
{
  "start_ts": 0,
  "end_ts": 1735689600,
  "by_model": [{"model_name":"gpt-4o","request_count":10,"total_quota":50000,...}],
  "by_day": [{"day":"2026-05-16","request_count":10,"total_quota":50000,...}]
}
```

### Admin 按用户

```json
[{"user_id":1,"username":"root","request_count":10,"total_quota":50000,...}]
```

## 跨库日期聚合

`common/db_sql.rs::day_bucket_expr(db_kind, "created_at")`：

| DB | 表达式 |
|----|--------|
| SQLite | `strftime('%Y-%m-%d', datetime(created_at, 'unixepoch'))` |
| MySQL | `DATE(FROM_UNIXTIME(created_at))` |
| PostgreSQL | `to_char(to_timestamp(created_at), 'YYYY-MM-DD')` |

`AppState.db_kind` 来自 `DATABASE_URL`（`setting::database_kind`）。

连接使用 `sqlx::AnyPool` + `sqlx::any::install_default_drivers()`。

## Code map

| 文件 | 职责 |
|------|------|
| `model/report.rs` | SQL 聚合 |
| `service/report.rs` | `user_report`, `admin_*` |
| `controller/report.rs` | HTTP + 时间范围默认 |
| `router/api.rs` | 路由注册 |

## 扩展清单

- [ ] 按 token_id 维度报表
- [ ] CSV 导出
- [ ] Redis 缓存热聚合

## Reference (Go)

`model/usedata.go`, dashboard 统计接口
