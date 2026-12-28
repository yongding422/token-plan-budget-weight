mod app;
mod config;
mod providers;
mod ui;
mod usage;

use config::WidgetConfig;

fn single_instance_lock() -> bool {
    let path = std::env::temp_dir().join("token-plan-budget-weight.lock");
    if path.exists() {
        return false;
    }
    let _ = std::fs::write(&path, std::process::id().to_string());
    true
}

fn main() {
    env_logger::init();
    if !single_instance_lock() {
        // Already running; exit silently.
        return;
    }
    let cfg = WidgetConfig::load();
    let mut state = app::AppState::new(cfg);
    state.refresh_once();
    for s in &state.snapshots {
        if let Some(err) = &s.error {
            log::warn!("{}: {}", s.provider, err);
        } else {
            log::info!("{}: {} / {:?}", s.provider, s.tokens_used, s.tokens_limit);
        }
    }
    let _ = state.config.save();
}
