---
name: domestic-channels
description: >-
  China domestic LLM channels: Baidu ERNIE, Xunfei Spark (dedicated adaptors),
  plus OpenAI-compat for DeepSeek/Ali/Zhipu/Moonshot. Streaming SSE support.
---

# Domestic Channels (国内模型)

> 适配器模式 [channel-adaptor](../channel-adaptor/SKILL.md) · Chat 流程 [relay-chat](../relay-chat/SKILL.md)

## Channel type IDs（节选）

| ID | 厂商 | Adaptor |
|----|------|---------|
| 15 | Baidu ERNIE | `BaiduAdaptor`（专用 REST） |
| 16 | Zhipu | `OpenAiCompatAdaptor` |
| 17 | Ali DashScope | `OpenAiCompatAdaptor` |
| 18 | Xunfei Spark | `XunfeiAdaptor`（WebSocket → SSE） |
| 25 | Moonshot | `OpenAiCompatAdaptor` |
| 40 | SiliconFlow | `OpenAiCompatAdaptor` |
| 43 | DeepSeek | `OpenAiCompatAdaptor` |

完整列表：`src/constant/channel.rs`

## 专用 Adaptor

### 百度（type 15）

- Key 格式：`api_key|secret_key`
- OAuth token 缓存 → `rpc/2.0/ai_custom/v1/wenxinworkshop/chat/{suffix}`
- **流式**：上游 JSON 行 → OpenAI SSE chunk + 终帧 usage
- 代码：`relay/channel/baidu/mod.rs`

### 讯飞（type 18）

- Key 格式：`app_id|api_key|api_secret`
- WebSocket + HMAC 鉴权（`SparkDesk-v3.5` → `/v3.5/chat`）
- **流式**：WS 帧 → SSE；status=2 结束
- 代码：`relay/channel/xunfei/mod.rs`

### OpenAI 兼容

`relay/channel/openai_compat.rs` — 配置 `base_url` + Bearer

## 注册

`relay/mod.rs::get_adaptor` — Baidu / Xunfei 优先，其余 `is_openai_compatible()`

## 渠道配置

```sql
UPDATE channels SET key='YOUR_KEY|YOUR_SECRET', status=1 WHERE type=15;
UPDATE channels SET key='app_id|api_key|api_secret', status=1 WHERE type=18;
```

种子数据：`model/mod.rs::seed_if_empty`

## 计费

国内模型表达式见 `model_billing_exprs`（如 `ERNIE-4.0`, `SparkDesk-v3.5`）。

结算走用户额度池，见 [usage-accounting](../usage-accounting/SKILL.md)。

## 扩展清单

- [ ] 腾讯 / MiniMax 专用协议
- [ ] Embedding / 图片国内渠道
- [ ] 渠道级 model remap

## Reference (Go)

`relay/channel/baidu/`, `relay/channel/xunfei/`
