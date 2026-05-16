# new-api-rs Agent Skills Index

本目录按 **功能域** 组织 skill，与 Go 版 `new-api` 的 `AGENTS.md` / `.agents/skills/` 对应。  
修改某功能前，先打开对应 `SKILL.md`。

## 基础设施 & 规范

| Skill | 用途 | 主要代码 |
|-------|------|----------|
| [rust-architecture](./rust-architecture/SKILL.md) | 模块划分、分层、请求总览 | 全仓库 |
| [json-serde](./json-serde/SKILL.md) | JSON 序列化规范（Rule 1） | `src/common/json.rs` |
| [database-compat](./database-compat/SKILL.md) | 三库兼容、迁移（Rule 2） | `migrations/`, `src/model/` |
| [error-handling](./error-handling/SKILL.md) | `AppError`、429 限流 | `src/common/error.rs` |
| [app-bootstrap](./app-bootstrap/SKILL.md) | AnyPool 启动、限流/预扣 env | `src/main.rs`, `src/setting/` |
| [i18n-backend](./i18n-backend/SKILL.md) | 后端 en/zh 文案 | `src/i18n/` |

## 认证 & 用户

| Skill | 用途 | 主要代码 |
|-------|------|----------|
| [auth-session](./auth-session/SKILL.md) | JWT + API Key、用户额度门禁 | `src/service/auth.rs`, `src/middleware/` |
| [token-management](./token-management/SKILL.md) | **用户统一额度**、多 Key CRUD | `src/service/token.rs`, `src/model/token.rs` |
| [quota-protection](./quota-protection/SKILL.md) | 原子预扣、限流、防超额 | `src/service/quota.rs`, `src/middleware/rate_limit.rs` |

## 中继 & 渠道

| Skill | 用途 | 主要代码 |
|-------|------|----------|
| [api-router](./api-router/SKILL.md) | relay / api / video / 报表路由 | `src/router/` |
| [relay-dto](./relay-dto/SKILL.md) | 上游 DTO、零值语义（Rule 5） | `src/dto/openai.rs` |
| [relay-chat](./relay-chat/SKILL.md) | Chat + 流式 SSE 结算 | `src/controller/relay.rs` |
| [channel-routing](./channel-routing/SKILL.md) | 按分组/模型选渠道 | `src/service/channel.rs` |
| [channel-adaptor](./channel-adaptor/SKILL.md) | 新增上游适配器（Rule 4） | `src/relay/channel/` |
| [domestic-channels](./domestic-channels/SKILL.md) | 百度/讯飞专用 + 国内 compat | `relay/channel/baidu`, `xunfei` |

## 计费 & 用量

| Skill | 用途 | 主要代码 |
|-------|------|----------|
| [usage-accounting](./usage-accounting/SKILL.md) | 用户额度结算、logs、流式 | `src/service/usage.rs` |
| [billing-expr](./billing-expr/SKILL.md) | 表达式计费（evalexpr） | `src/pkg/billingexpr/` |
| [usage-reports](./usage-reports/SKILL.md) | 按用户/模型/日聚合报表 | `src/model/report.rs`, `src/service/report.rs` |

## 多媒体 / 异步

| Skill | 用途 | 主要代码 |
|-------|------|----------|
| [video-task-relay](./video-task-relay/SKILL.md) | 视频 POST+轮询+差额结算 | `src/service/task.rs` |

## 与 new-api (Go) skill 对照

| new-api-rs | new-api (Go) |
|------------|--------------|
| `quota-protection` | `middleware/model-rate-limit.go` + `service/quota.go` |
| `token-management`（用户级） | `model/token.go`（Go 仍为 per-token remain） |
| `billing-expr` | Rule 7 — `pkg/billingexpr/` |
| `usage-reports` | dashboard / `model/usedata.go` |

## 维护约定

- 新增功能域 → 新增 `skills/<name>/SKILL.md` + 更新本 README
- 行为变更 → 同步修改对应 skill，保持「代码路径 + 检查清单」可执行
