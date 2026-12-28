use crate::config::WidgetConfig;
use crate::providers;
use crate::usage::{Backoff, UsageSnapshot};

pub struct AppState {
    pub config: WidgetConfig,
    pub snapshots: Vec<UsageSnapshot>,
}

impl AppState {
    pub fn new(config: WidgetConfig) -> Self {
        Self {
            config,
            snapshots: vec![],
        }
    }

    pub fn refresh_once(&mut self) {
        let backoff = Backoff::default_policy();
        for p in &self.config.providers {
            let provider = providers::build_provider(p);
            let mut attempt = 0;
            loop {
                match provider.fetch_usage() {
                    Ok(snap) => {
                        self.snapshots.push(snap);
                        break;
                    }
                    Err(e) => {
                        if let Some(delay) = backoff.delay_for_attempt(attempt) {
                            attempt += 1;
                            std::thread::sleep(std::time::Duration::from_secs(delay));
                            continue;
                        }
                        self.snapshots.push(UsageSnapshot {
                            provider: p.name.clone(),
                            tokens_used: 0,
                            tokens_limit: None,
                            plan_name: None,
                            fetched_at: 0,
                            error: Some(e),
                            stale: true,
                        });
                        break;
                    }
                }
            }
        }
    }
}
