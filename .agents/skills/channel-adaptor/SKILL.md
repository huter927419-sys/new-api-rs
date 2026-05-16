---
name: channel-adaptor
description: >-
  Add or modify upstream provider adapters in relay/channel. Maps new-api Rule 4.
  Use when integrating a new LLM provider. For CN providers see domestic-channels.
---

# Channel Adaptor Workflow

> 国内厂商默认 base URL 见 [domestic-channels](../domestic-channels/SKILL.md)

## Trait `relay::channel::Adaptor`

```rust
async fn relay_chat(&self, info: &RelayInfo, body: &[u8]) -> AppResult<ChatCompletionResponse>;
async fn relay_chat_stream(&self, info: &RelayInfo, body: &[u8]) -> AppResult<Response<Body>>;
fn support_stream_options(&self) -> bool;
```

## 现有实现

| 模块 | 说明 |
|------|------|
| `relay/channel/openai_compat.rs` | OpenAI 兼容 HTTP + SSE（多数渠道） |
| `relay/channel/openai/mod.rs` | 重导出 compat |

## 注册

1. `constant/channel.rs` — `ChannelType` 枚举
2. `relay/mod.rs` — `get_adaptor()` 分支
3. OpenAI 兼容 → `OpenAiCompatAdaptor::new(channel_type)`

## OpenAI 兼容 vs 专用

| 类型 | 做法 |
|------|------|
| DeepSeek / Moonshot / Ali compat / 智谱 v4 | 仅配置 `base_url` + `key` |
| 百度 / 讯飞 / 签名 API | 新建 `channel/<name>/mod.rs` 实现 trait |

## Checklist

1. 确认是否支持 `stream_options.include_usage`
2. 注册 `get_adaptor`
3. 种子或文档中添加 `channels.models`
4. 更新 [domestic-channels](../domestic-channels/SKILL.md) 表格（如适用）

## Reference (Go)

`relay/relay_adaptor.go`, `relay/channel/*/adaptor.go`
