---
name: relay-chat
description: >-
  POST /v1/chat/completions: user quota reserve, adaptor relay, stream SSE
  billing. Use when changing chat relay behavior.
---

# Relay — Chat Completions

> 防护 [quota-protection](../quota-protection/SKILL.md) · 国内渠道 [domestic-channels](../domestic-channels/SKILL.md)

## 路由

| 方法 | 路径 | 中间件 |
|------|------|--------|
| GET | `/v1/models` | token_auth + rate_limit |
| POST | `/v1/chat/completions` | token_auth + rate_limit |

## 非流式

```
token_auth → rate_limit
  → parse ChatRequest
  → select_channel(group, model)
  → estimate_pre_consume (billing-expr / ratio, capped)
  → quota::reserve (用户原子预扣)
  → get_adaptor → relay_chat
  → settle_chat_usage 或 upstream 失败 release
```

## 流式

1. `stream: true`；compat 渠道 `stream_options.include_usage: true`
2. `relay_chat_stream` → SSE（百度/讯飞/OpenAI compat）
3. `wrap_stream_with_billing` 透传 + 解析 usage
4. 流结束结算；无 usage 则退款

SSE 工具：`relay/sse.rs`（`ChatStreamChunk` in `dto/openai.rs`）

## 关键文件

| 文件 | 职责 |
|------|------|
| `controller/relay.rs` | 编排 |
| `service/quota.rs` | 用户预扣 |
| `relay/mod.rs` | adaptor 分发 |
| `relay/stream_usage.rs` | 流式结算 |

## DTO

见 [relay-dto](../relay-dto/SKILL.md) — 可选字段用 `Option<T>` + `omitempty`

## Reference (Go)

`controller/relay.go`, `relay/compatible_handler.go`
