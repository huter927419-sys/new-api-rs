---
name: error-handling
description: >-
  AppError types and OpenAI-style JSON error responses for Axum handlers.
  Use when adding handlers or mapping upstream failures.
---

# Error Handling

## 类型 `common/error.rs`

```rust
pub enum AppError {
    Message(String),
    Unauthorized(String),
    NotFound(String),
    Upstream(String),
    TooManyRequests(String),
    Internal(anyhow::Error),
}
```

Handler 返回 `Result<T, AppError>`；`AppError: IntoResponse`。

## HTTP 映射

| Variant | Status | `error.type` |
|---------|--------|--------------|
| Unauthorized | 401 | `invalid_request_error` |
| NotFound | 404 | `not_found` |
| TooManyRequests | 429 | `rate_limit_exceeded` |
| Upstream | 502 | `upstream_error` |
| 其他 | 500 | `internal_error` |

响应体：

```json
{"error":{"message":"...","type":"invalid_request_error"}}
```

## 使用约定

- 业务校验 → `AppError::msg("...")`
- 鉴权失败 → `AppError::Unauthorized(...)`，可配合 `i18n::translate`
- 上游 HTTP 失败 → `AppError::Upstream(body)`
- DB/内部 → `.map_err(AppError::Internal)?` 或 `?` with From

## 别名

`pub type AppResult<T> = Result<T, AppError>;`

## 扩展清单

- [ ] 结构化错误码（对齐 new-api `types/error.go`）
- [ ] Relay panic recover 中间件
- [ ] 上游 status → 客户端 status 映射表

## Reference (Go)

`common/gin.go`, `types/error.go`
