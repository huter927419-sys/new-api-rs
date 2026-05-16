---
name: channel-routing
description: >-
  Select upstream channel by user/token group and requested model. Use when
  changing load balancing, priority, or group-based routing.
---

# Channel Routing

## 选择逻辑

`Channel::pick_for_group(pool, group, model)`:

1. `status = 1` 且 `group_name` 匹配
2. 按 `priority DESC, weight DESC, id ASC` 排序
3. 第一个 `supports_model(model)` 的渠道胜出

空 `models` 字段表示支持所有模型。

## 调用点

- `controller/relay.rs` — chat（解析 body 后知 model）
- `controller/task.rs` — video task
- `service/channel.rs` — `select_channel()` 封装错误为 `No available channel`

## 分组来源

来自 `RelayContext.group`（见 [auth-session](../auth-session/SKILL.md)）。

## 渠道表 `channels`

| 字段 | 含义 |
|------|------|
| `type` | `ChannelType` 整型 ID |
| `key` | 上游 API Key |
| `base_url` | 上游根 URL（可空则用类型默认） |
| `models` | 逗号分隔模型列表 |
| `group_name` | 用户分组 |
| `priority` / `weight` | 优先级与权重 |

## 模型列表 API

`GET /v1/models` 聚合所有 enabled 渠道的 `models`，去重后返回。

## 扩展清单

- [ ] 加权随机（new-api `Distribute` 中间件）
- [ ] 跨分组重试 `cross_group_retry`
- [ ] 渠道缓存 + Redis 同步（new-api `InitChannelCache`）
- [ ] 自动测速 / 熔断

## Reference (Go)

`middleware/distributor.go`, `model/channel.go`
