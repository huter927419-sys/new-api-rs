pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct Config {
    pub listen_addr: String,
    pub database_url: String,
    pub session_secret: String,
    pub relay_rate_limit: RelayRateLimitConfig,
}

#[derive(Debug, Clone)]
pub struct RelayRateLimitConfig {
    pub enabled: bool,
    /// Max relay requests per token per minute.
    pub token_rpm: u32,
    /// Max relay requests per client IP per minute.
    pub ip_rpm: u32,
}

impl RelayRateLimitConfig {
    pub fn from_env() -> Self {
        Self {
            enabled: env_bool("RELAY_RATE_LIMIT_ENABLED", true),
            token_rpm: env_u32("RELAY_RATE_LIMIT_RPM", 60),
            ip_rpm: env_u32("RELAY_IP_RATE_LIMIT_RPM", 120),
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            listen_addr: std::env::var("LISTEN").unwrap_or_else(|_| "127.0.0.1:3000".into()),
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:data.db?mode=rwc".into()),
            session_secret: std::env::var("SESSION_SECRET")
                .unwrap_or_else(|_| "new-api-rs-dev-secret".into()),
            relay_rate_limit: RelayRateLimitConfig::from_env(),
        }
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    std::env::var(key)
        .ok()
        .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
        .unwrap_or(default)
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Hard cap for a single request pre-consume reservation.
pub fn max_pre_consume_quota() -> i64 {
    std::env::var("MAX_PRE_CONSUME_QUOTA")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(500_000)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseKind {
    Sqlite,
    Mysql,
    Postgres,
}

pub fn database_kind(url: &str) -> DatabaseKind {
    if url.starts_with("postgres://") || url.starts_with("postgresql://") {
        DatabaseKind::Postgres
    } else if url.starts_with("mysql://") {
        DatabaseKind::Mysql
    } else {
        DatabaseKind::Sqlite
    }
}
