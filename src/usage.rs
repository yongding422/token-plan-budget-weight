use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSnapshot {
    pub provider: String,
    pub tokens_used: u64,
    pub tokens_limit: Option<u64>,
    pub plan_name: Option<String>,
    pub fetched_at: u64,
    pub error: Option<String>,
    pub stale: bool,
}

pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn fetch_usage(&self) -> Result<UsageSnapshot, String>;
}

#[derive(Debug, Clone)]
pub struct Backoff {
    pub retries: u32,
    pub delays: Vec<u64>,
}

impl Backoff {
    pub fn default_policy() -> Self {
        Self {
            retries: 3,
            delays: vec![2, 4, 8],
        }
    }

    pub fn delay_for_attempt(&self, attempt: u32) -> Option<u64> {
        if attempt < self.retries {
            self.delays.get(attempt as usize).copied()
        } else {
            None
        }
    }
}

pub fn clamp_monitor(
    x: i32,
    y: i32,
    screen_w: i32,
    screen_h: i32,
    win_w: i32,
    win_h: i32,
) -> (i32, i32) {
    let max_x = (screen_w - win_w).max(0);
    let max_y = (screen_h - win_h).max(0);
    (x.clamp(0, max_x), y.clamp(0, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backoff_delays() {
        let b = Backoff::default_policy();
        assert_eq!(b.delay_for_attempt(0), Some(2));
        assert_eq!(b.delay_for_attempt(1), Some(4));
        assert_eq!(b.delay_for_attempt(2), Some(8));
        assert_eq!(b.delay_for_attempt(3), None);
    }
    #[test]
    fn clamp_monitor_offscreen() {
        assert_eq!(clamp_monitor(-50, -10, 1920, 1080, 200, 100), (0, 0));
        assert_eq!(clamp_monitor(2000, 2000, 1920, 1080, 200, 100), (1720, 980));
    }
}
