# CLAUDE.md — Project Conventions for new-api-rs

与 `AGENTS.md` 保持同步。Agent 执行任务前请先阅读：

- **Skill 总索引**：[`.agents/skills/README.md`](.agents/skills/README.md)
- **项目规范**：[AGENTS.md](./AGENTS.md)

按功能查找 skill（节选）：

| 任务 | Skill |
|------|-------|
| 加 HTTP 路由 | `api-router` |
| 登录 / 鉴权 | `auth-session` |
| Chat 中继 | `relay-chat` |
| 国内模型 | `domestic-channels` |
| 用量/logs | `usage-accounting` |
| 视频 task | `video-task-relay` |
| 新上游 | `channel-adaptor` |
| 数据库迁移 | `database-compat` |
