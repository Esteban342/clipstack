use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub toggle: String,
    pub prev: String,
    pub next: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle: String::from("Alt + V"),
            prev: String::from("Alt + Shift + Q"),
            next: String::from("Alt + Shift + W"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub lang: String,
    pub accent: String,
    pub live_undo_swap: bool,
    pub ignore_private: bool,
    pub hotkeys: HotkeyConfig,
    pub excluded_apps: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            lang: String::from("es"),
            accent: String::from("#ff5a36"),
            live_undo_swap: true,
            ignore_private: true,
            hotkeys: HotkeyConfig::default(),
            excluded_apps: vec![
                String::from("Bitwarden"),
                String::from("KeePass"),
                String::from("1Password"),
            ],
        }
    }
}

pub struct SettingsStore {
    inner: Mutex<AppSettings>,
    dir: Option<PathBuf>,
}

impl SettingsStore {
    pub fn with_persistence(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        let loaded = load_settings(&base_dir);
        Self {
            inner: Mutex::new(loaded),
            dir: Some(base_dir),
        }
    }

    pub fn new() -> Self {
        Self {
            inner: Mutex::new(AppSettings::default()),
            dir: None,
        }
    }

    pub fn get(&self) -> AppSettings {
        self.inner
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn update(&self, next: AppSettings) -> AppSettings {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = next.clone();
            if let Some(dir) = &self.dir {
                let _ = save_settings(dir, &guard);
            }
        }
        next
    }

    pub fn is_live_undo_enabled(&self) -> bool {
        self.inner
            .lock()
            .map(|g| g.live_undo_swap)
            .unwrap_or(true)
    }

    pub fn should_ignore_private(&self) -> bool {
        self.inner
            .lock()
            .map(|g| g.ignore_private)
            .unwrap_or(true)
    }

    pub fn is_title_excluded(&self, window_title: &str) -> bool {
        let low = window_title.to_lowercase();
        self.inner
            .lock()
            .map(|g| {
                g.excluded_apps
                    .iter()
                    .any(|app| !app.trim().is_empty() && low.contains(&app.trim().to_lowercase()))
            })
            .unwrap_or(false)
    }
}

fn settings_path(base_dir: &Path) -> PathBuf {
    base_dir.join("settings.json")
}

fn load_settings(base_dir: &Path) -> AppSettings {
    let Ok(raw) = fs::read_to_string(settings_path(base_dir)) else {
        return AppSettings::default();
    };
    serde_json::from_str::<AppSettings>(&raw).unwrap_or_default()
}

fn save_settings(base_dir: &Path, settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Error serializando ajustes: {e}"))?;
    let tmp = base_dir.join("settings.json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Error escribiendo ajustes: {e}"))?;
    fs::rename(&tmp, settings_path(base_dir))
        .map_err(|e| format!("Error guardando ajustes: {e}"))?;
    Ok(())
}