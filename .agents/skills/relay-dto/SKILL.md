---
name: relay-dto
description: >-
  Request DTO semantics for upstream relay. Maps new-api Rule 6 (pointer +
  omitempty). Use when defining chat/completion request structs.
---

# Relay DTO — Explicit Zero Values

> 使用场景：[relay-chat](../relay-chat/SKILL.md) 请求解析与上游转发

## Semantics

| Client JSON | Rust field | Upstream JSON |
|-------------|------------|---------------|
| field absent | `None` | omitted |
| `"temperature": 0` | `Some(0.0)` | `"temperature": 0` |
| `"stream": false` | `Some(false)` | `"stream": false` |

## Pattern

```rust
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}
```

## Do not

Use `#[serde(default)]` on scalars without `Option` — zero values will be dropped on serialize with `skip_serializing_if` on wrong types.

## Location

OpenAI chat DTOs: `src/dto/openai.rs`
