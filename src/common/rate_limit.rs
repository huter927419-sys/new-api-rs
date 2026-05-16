use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static LIMITER: OnceLock<Mutex<HashMap<String, Window>>> = OnceLock::new();

#[derive(Debug, Clone)]
struct Window {
    count: u32,
    started: Instant,
}

impl Window {
    fn new() -> Self {
        Self {
            count: 0,
            started: Instant::now(),
        }
    }
}

/// Fixed-window rate limit. Returns `true` if the request is allowed.
pub fn allow(key: &str, max_per_window: u32, window: Duration) -> bool {
    if max_per_window == 0 {
        return true;
    }
    let store = LIMITER.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = store.lock().expect("rate limit lock");
    let entry = guard.entry(key.to_string()).or_insert_with(Window::new);
    if entry.started.elapsed() >= window {
        *entry = Window::new();
    }
    if entry.count >= max_per_window {
        return false;
    }
    entry.count += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_limit() {
        let key = format!("test-{}", uuid::Uuid::new_v4());
        assert!(allow(&key, 2, Duration::from_secs(60)));
        assert!(allow(&key, 2, Duration::from_secs(60)));
        assert!(!allow(&key, 2, Duration::from_secs(60)));
    }
}
