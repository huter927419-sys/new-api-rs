-- Usage logs enrichment, async tasks, model ratios

ALTER TABLE logs ADD COLUMN username TEXT NOT NULL DEFAULT '';
ALTER TABLE logs ADD COLUMN token_name TEXT NOT NULL DEFAULT '';
ALTER TABLE logs ADD COLUMN log_type INTEGER NOT NULL DEFAULT 2;
ALTER TABLE logs ADD COLUMN is_stream INTEGER NOT NULL DEFAULT 0;
ALTER TABLE logs ADD COLUMN use_time_secs INTEGER NOT NULL DEFAULT 0;
ALTER TABLE logs ADD COLUMN group_name TEXT NOT NULL DEFAULT '';
ALTER TABLE logs ADD COLUMN content TEXT NOT NULL DEFAULT '';
ALTER TABLE logs ADD COLUMN ip TEXT NOT NULL DEFAULT '';
ALTER TABLE logs ADD COLUMN request_id TEXT NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id TEXT NOT NULL UNIQUE,
    user_id INTEGER NOT NULL,
    token_id INTEGER NOT NULL DEFAULT 0,
    channel_id INTEGER NOT NULL DEFAULT 0,
    model TEXT NOT NULL DEFAULT '',
    action TEXT NOT NULL DEFAULT 'video',
    status TEXT NOT NULL DEFAULT 'pending',
    quota INTEGER NOT NULL DEFAULT 0,
    prompt_tokens INTEGER NOT NULL DEFAULT 0,
    completion_tokens INTEGER NOT NULL DEFAULT 0,
    properties TEXT NOT NULL DEFAULT '{}',
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_tasks_user_id ON tasks(user_id);
CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
CREATE INDEX IF NOT EXISTS idx_logs_user_id ON logs(user_id);
CREATE INDEX IF NOT EXISTS idx_logs_token_id ON logs(token_id);

CREATE TABLE IF NOT EXISTS model_ratios (
    model_name TEXT PRIMARY KEY,
    model_ratio REAL NOT NULL DEFAULT 1.0,
    completion_ratio REAL NOT NULL DEFAULT 1.0,
    fixed_price REAL NOT NULL DEFAULT 0.0
);

-- Default ratios (quota = tokens * ratio * 500 / 500000 — see billing.rs)
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('gpt-4o', 1.25, 4.0);
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('gpt-4o-mini', 0.075, 0.3);
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('deepseek-chat', 0.14, 0.28);
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('qwen-plus', 0.4, 1.2);
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('glm-4-flash', 0.1, 0.1);
INSERT OR IGNORE INTO model_ratios (model_name, model_ratio, completion_ratio) VALUES ('moonshot-v1-8k', 0.84, 0.84);
