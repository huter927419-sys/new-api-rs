CREATE TABLE IF NOT EXISTS model_billing_exprs (
    model_name TEXT PRIMARY KEY,
    expr TEXT NOT NULL DEFAULT '',
    group_ratio REAL NOT NULL DEFAULT 1.0,
    billing_mode TEXT NOT NULL DEFAULT 'expr'
);

INSERT OR IGNORE INTO model_billing_exprs (model_name, expr, group_ratio) VALUES
('gpt-4o', 'tier("base", p * 2.5 + c * 15)', 1.0),
('gpt-4o-mini', 'tier("base", p * 0.075 + c * 0.3)', 1.0),
('deepseek-chat', 'tier("base", p * 0.14 + c * 0.28)', 1.0),
('qwen-plus', 'tier("base", p * 0.4 + c * 1.2)', 1.0),
('ERNIE-4.0', 'tier("base", p * 0.8 + c * 2.4)', 1.0),
('SparkDesk-v3.5', 'tier("base", p * 0.5 + c * 1.0)', 1.0),
('sora-2', 'tier("video", 100000)', 1.0);

ALTER TABLE tasks ADD COLUMN upstream_task_id TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_logs_user_model ON logs(user_id, model_name);
CREATE INDEX IF NOT EXISTS idx_logs_user_created ON logs(user_id, created_at);
