---
name: video-task-relay
description: >-
  Async video generation: upstream POST + poll + user-level quota settlement.
  OpenAI /v1/videos compatible. Use when extending task relay or billing.
---

# Video & Task Relay

> 额度 [quota-protection](../quota-protection/SKILL.md) · 计费 [billing-expr](../billing-expr/SKILL.md)

## 路由

| 方法 | 路径 |
|------|------|
| POST | `/v1/videos`, `/v1/video/generations` |
| GET | `/v1/videos/{task_id}`, `/v1/video/generations/{task_id}` |

鉴权：API Key + `relay_rate_limit`

## 流程

```
POST create
  → billing::calculate_quota (expr 固定价如 sora-2)
  → quota::reserve (用户预扣)
  → upstream POST {base}/v1/videos
  → tasks 表 + consume log
  → tokio 后台 poll (5s × 120)
GET fetch
  → 可选 refresh_task_from_upstream
```

### 轮询终态

- `claim_terminal_settlement` — 幂等，防重复结算
- `settle_video_delta` — 用户差额 + `Token::touch_and_add_usage`
- 失败 → 用户退款 + refund log

上游 POST 失败 → `quota::release`

## 数据模型 `tasks`

| 字段 | 说明 |
|------|------|
| `task_id` | 本地 ID `task_{uuid}` |
| `upstream_task_id` | 上游 task id |
| `user_id`, `token_id`, `channel_id` | 归属 |
| `quota` | 预扣量 |
| `status` | pending / running / success / failed |
| `properties` | 上游 JSON |

迁移：`003` 增加 `upstream_task_id`；`004` 用户级 token 策略。

## Code map

| 文件 | 职责 |
|------|------|
| `relay/channel/task/openai_video.rs` | POST/GET 上游 |
| `service/task.rs` | submit, poll, settle |
| `controller/task.rs` | HTTP |
| `model/task.rs` | CRUD, `claim_terminal_settlement` |

## 扩展清单

- [ ] `GET .../content` 代理下载
- [ ] Kling / Jimeng 专用 adaptor
- [ ] 持久化 poll 队列（重启恢复）

## Reference (Go)

`relay/relay_task.go`, `relay/channel/task/sora/`
