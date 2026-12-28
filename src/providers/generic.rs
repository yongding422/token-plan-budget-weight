use crate::config::ProviderConfig;
use crate::usage::{Provider, UsageSnapshot};
use serde_json::Value;

pub struct GenericProvider {
    cfg: ProviderConfig,
}

impl GenericProvider {
    pub fn new(cfg: ProviderConfig) -> Self {
        Self { cfg }
    }

    fn json_path<'a>(&self, v: &'a Value, path: &str) -> Option<&'a Value> {
        let mut cur = v;
        for seg in path.split('.') {
            cur = cur.get(seg)?;
        }
        Some(cur)
    }
}

impl Provider for GenericProvider {
    fn name(&self) -> &str {
        &self.cfg.name
    }

    fn fetch_usage(&self) -> Result<UsageSnapshot, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())?;
        let mut req = client.get(&self.cfg.endpoint);
        req = req.bearer_auth(&self.cfg.api_key);
        for (k, v) in &self.cfg.extra {
            if k == "json_path" {
                continue;
            }
            req = req.header(k, v);
        }
        let resp = req.send().map_err(|e| e.to_string())?;
        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err("rate limited".to_string());
        }
        if !resp.status().is_success() {
            return Err(format!("http {}", resp.status()));
        }
        let json: Value = resp.json().map_err(|e| e.to_string())?;
        let path = self
            .cfg
            .extra
            .get("json_path")
            .map(|s| s.as_str())
            .unwrap_or("tokens_used");
        let used = self
            .json_path(&json, path)
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let limit = self
            .cfg
            .extra
            .get("limit_path")
            .and_then(|p| self.json_path(&json, p))
            .and_then(|v| v.as_u64());
        let plan = self
            .cfg
            .extra
            .get("plan_path")
            .and_then(|p| self.json_path(&json, p))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Ok(UsageSnapshot {
            provider: self.cfg.name.clone(),
            tokens_used: used,
            tokens_limit: limit,
            plan_name: plan,
            fetched_at: now,
            error: None,
            stale: false,
        })
    }
}
