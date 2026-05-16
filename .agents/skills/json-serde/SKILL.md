---
name: json-serde
description: >-
  JSON marshal/unmarshal conventions for new-api-rs. Maps new-api Rule 1
  (common/json.go). Use when parsing or emitting JSON in business code.
---

# JSON / Serde Conventions

## Rule

In `controller/`, `service/`, `relay/`, and `model/`:

- **Do** use `crate::common::json::{to_vec, from_slice, from_str, from_reader}`
- **Avoid** direct `serde_json::to_vec` / `from_slice` in business logic

DTO structs in `dto/` may use `#[derive(Serialize, Deserialize)]` normally.

## API

```rust
use crate::common::json;

let body = json::to_vec(&value)?;
let req: ChatRequest = json::from_slice(&bytes)?;
```

## Raw JSON fields

Use `serde_json::Value` or `serde_json::raw::RawValue` in DTOs for passthrough; marshal via `json::to_vec` when re-sending upstream.

## Future

Swap backend to `sonic-rs` or `simd-json` by changing only `common/json.rs`.
