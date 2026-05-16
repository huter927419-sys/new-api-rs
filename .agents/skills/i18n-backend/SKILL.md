---
name: i18n-backend
description: >-
  Backend internationalization (en/zh) for API error messages. Maps new-api
  i18n/. Frontend i18n remains in new-api web/default.
---

# Backend i18n

## 文件

```
src/i18n/locales/en.json
src/i18n/locales/zh.json
```

扁平 JSON：key 为英文源字符串。

## API

```rust
use crate::i18n::{translate, locale_from_header};

let msg = translate("Invalid token", &locale);
let locale = locale_from_header(headers.get("accept-language").and_then(|h| h.to_str().ok()));
```

## 已用 key（示例）

- `Invalid token`, `Token expired`, `Insufficient quota`
- `No available channel`, `Unauthorized`

新增错误文案时 **同时更新 en.json 与 zh.json**。

## 与前端

Dashboard UI 翻译在 Go 仓 `web/default/src/i18n/`，skill 为 new-api 的 `i18n-translate`。  
Rust 仓仅负责 **API 返回 message** 的后端翻译。

## Reference (Go)

`i18n/` — go-i18n
