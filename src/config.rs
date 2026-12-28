use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub kind: String,
    pub endpoint: String,
    pub api_key: String,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    #[serde(default = "default_refresh")]
    pub refresh_interval_secs: u64,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default = "default_always_on_top")]
    pub always_on_top: bool,
    #[serde(default)]
    pub position: Option<Position>,
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
}

fn default_refresh() -> u64 {
    300
}
fn default_opacity() -> f32 {
    0.85
}
fn default_always_on_top() -> bool {
    true
}

impl WidgetConfig {
    pub fn clamp_opacity(v: f32) -> f32 {
        let stepped = (v / 0.05).round() * 0.05;
        stepped.clamp(0.3, 1.0)
    }

    pub fn config_path() -> Option<PathBuf> {
        directories::ProjectDirs::from("", "", "token-plan-budget-weight")
            .map(|p| p.config_dir().join("config.toml"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if let Ok(s) = fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str(&s) {
                    return cfg;
                }
            }
        }
        Self {
            refresh_interval_secs: default_refresh(),
            opacity: default_opacity(),
            always_on_top: true,
            position: None,
            providers: vec![],
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let s = toml::to_string_pretty(self).unwrap_or_default();
            fs::write(path, s)?;
        }
        Ok(())
    }
}

pub fn clamp_position(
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
    fn opacity_clamp() {
        assert_eq!(WidgetConfig::clamp_opacity(0.84), 0.85);
        assert_eq!(WidgetConfig::clamp_opacity(0.1), 0.3);
        assert_eq!(WidgetConfig::clamp_opacity(1.5), 1.0);
    }
    #[test]
    fn position_clamp() {
        assert_eq!(clamp_position(-10, -10, 1920, 1080, 200, 100), (0, 0));
        assert_eq!(
            clamp_position(2000, 2000, 1920, 1080, 200, 100),
            (1720, 980)
        );
    }
}
