use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

use crate::models::AppStateConfig;

fn config_path(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&dir);
    dir.join("config.json")
}

pub fn load_config(app: &AppHandle) -> AppStateConfig {
    let path = config_path(app);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppStateConfig>(&raw) {
            return cfg;
        }
    }
    AppStateConfig::default()
}

pub fn save_config(app: &AppHandle, cfg: &AppStateConfig) {
    let path = config_path(app);
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}
