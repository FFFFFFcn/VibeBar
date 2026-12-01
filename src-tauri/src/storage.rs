use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::pty_quota::QuotaSnapshot;

/// Allowed low-frequency auto-refresh intervals (minutes).
/// `0` means manual-only (safest default).
pub const ALLOWED_INTERVALS: &[u32] = &[0, 15, 30, 60];

pub const PROVIDER_ANTIGRAVITY: &str = "antigravity";
pub const PROVIDER_CODEX: &str = "codex";
pub const PROVIDER_CLAUDE: &str = "claude";
pub const ALL_PROVIDERS: &[&str] = &[PROVIDER_ANTIGRAVITY, PROVIDER_CODEX, PROVIDER_CLAUDE];

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn normalize_provider(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "codex" => PROVIDER_CODEX,
        "claude" => PROVIDER_CLAUDE,
        _ => PROVIDER_ANTIGRAVITY,
    }
}

pub fn normalize_tray_provider(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "antigravity" => PROVIDER_ANTIGRAVITY,
        "codex" => PROVIDER_CODEX,
        "claude" => PROVIDER_CLAUDE,
        _ => "active",
    }
}

fn sanitize_optional_path(path: Option<String>) -> Option<String> {
    path.and_then(|p| {
        let trimmed = p.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppSettings {
    /// UI & tray language: "auto" (follow OS locale), "en", or "zh".
    pub language: String,
    /// Auto-refresh interval in minutes: 0 (manual), 15, 30, or 60.
    pub refresh_interval_minutes: u32,
    /// Currently selected provider tab: "antigravity", "codex", or "claude".
    pub active_provider: String,
    /// Optional explicit path to the official `agy` binary.
    pub custom_agy_path: Option<String>,
    /// Optional explicit path to the official `codex` binary.
    pub custom_codex_path: Option<String>,
    /// Optional explicit path to the official `claude` binary.
    pub custom_claude_path: Option<String>,
    /// Show compact percentage next to the macOS menu bar icon.
    pub show_tray_title: bool,
    /// Which provider's quota is shown in the menu bar: "active", "antigravity", "codex", or "claude".
    pub tray_provider: String,
    /// Keep popover window pinned above other windows.
    pub pinned: bool,
    /// Hide account email in the UI (privacy mode for screenshots/streaming).
    pub mask_account: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            refresh_interval_minutes: 0, // Safe default: manual refresh only
            active_provider: PROVIDER_ANTIGRAVITY.to_string(),
            custom_agy_path: None,
            custom_codex_path: None,
            custom_claude_path: None,
            show_tray_title: true,
            tray_provider: "active".to_string(),
            pinned: false,
            mask_account: false,
        }
    }
}

impl AppSettings {
    pub fn sanitize(mut self) -> Self {
        self.language = match self.language.trim().to_ascii_lowercase().as_str() {
            "en" => "en".to_string(),
            "zh" | "zh-cn" | "zh-hans" | "zh-tw" | "zh-hant" => "zh".to_string(),
            _ => "auto".to_string(),
        };
        if !ALLOWED_INTERVALS.contains(&self.refresh_interval_minutes) {
            self.refresh_interval_minutes = 0;
        }
        self.active_provider = normalize_provider(&self.active_provider).to_string();
        self.tray_provider = normalize_tray_provider(&self.tray_provider).to_string();
        self.custom_agy_path = sanitize_optional_path(self.custom_agy_path);
        self.custom_codex_path = sanitize_optional_path(self.custom_codex_path);
        self.custom_claude_path = sanitize_optional_path(self.custom_claude_path);
        self
    }
}

fn app_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("agy-usage")
}

fn legacy_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("agy-quota")
}

fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

fn cache_filename_for(provider: &str) -> Option<&'static str> {
    match provider.trim().to_ascii_lowercase().as_str() {
        PROVIDER_ANTIGRAVITY => Some("last-quota.json"),
        PROVIDER_CODEX => Some("last-quota-codex.json"),
        PROVIDER_CLAUDE => Some("last-quota-claude.json"),
        _ => None,
    }
}

fn cache_path_for(provider: &str) -> Option<PathBuf> {
    cache_filename_for(provider).map(|name| app_data_dir().join(name))
}

fn write_atomic_json(path: &Path, json: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data.json");
    let tmp = path.with_file_name(format!(".{file_name}.{pid}.{seq}.tmp"));

    if let Err(e) = fs::write(&tmp, json) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Failed to write temp file: {e}"));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Failed to commit file: {e}"));
    }
    Ok(())
}

pub fn settings_file_exists() -> bool {
    settings_path().is_file() || legacy_data_dir().join("settings.json").is_file()
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    let fallback = legacy_data_dir().join("settings.json");
    let raw = fs::read_to_string(&path).or_else(|_| fs::read_to_string(&fallback));
    raw.ok()
        .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
        .map(AppSettings::sanitize)
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    write_atomic_json(&settings_path(), &json)
}

pub fn load_cached_snapshot_for(provider: &str) -> Option<QuotaSnapshot> {
    let normalized = match provider.trim().to_ascii_lowercase().as_str() {
        PROVIDER_ANTIGRAVITY => PROVIDER_ANTIGRAVITY,
        PROVIDER_CODEX => PROVIDER_CODEX,
        PROVIDER_CLAUDE => PROVIDER_CLAUDE,
        _ => return None,
    };
    let path = cache_path_for(normalized)?;
    let raw = if normalized == PROVIDER_ANTIGRAVITY {
        let fallback = legacy_data_dir().join("last-quota.json");
        fs::read_to_string(&path)
            .or_else(|_| fs::read_to_string(&fallback))
            .ok()?
    } else {
        fs::read_to_string(&path).ok()?
    };
    let mut snap = serde_json::from_str::<QuotaSnapshot>(&raw).ok()?;
    snap.provider = normalized.to_string();
    snap.cached = true;
    Some(snap)
}

pub fn save_cached_snapshot_for(provider: &str, snapshot: &QuotaSnapshot) {
    let Some(path) = cache_path_for(provider) else {
        return;
    };
    let mut to_save = snapshot.clone();
    to_save.provider = normalize_provider(provider).to_string();
    if let Ok(json) = serde_json::to_string_pretty(&to_save) {
        let _ = write_atomic_json(&path, &json);
    }
}

#[allow(dead_code)]
pub fn load_cached_snapshot() -> Option<QuotaSnapshot> {
    load_cached_snapshot_for(PROVIDER_ANTIGRAVITY)
}

#[allow(dead_code)]
pub fn save_cached_snapshot(snapshot: &QuotaSnapshot) {
    let provider = if snapshot.provider.trim().is_empty() {
        PROVIDER_ANTIGRAVITY
    } else {
        snapshot.provider.as_str()
    };
    save_cached_snapshot_for(provider, snapshot);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_legacy_settings_with_multi_provider_defaults() {
        let raw = r#"{
            "language": "zh",
            "refresh_interval_minutes": 30,
            "custom_agy_path": "/usr/local/bin/agy",
            "show_tray_title": false,
            "pinned": true,
            "mask_account": true
        }"#;
        let parsed: AppSettings = serde_json::from_str(raw).unwrap();
        let clean = parsed.sanitize();
        assert_eq!(clean.language, "zh");
        assert_eq!(clean.refresh_interval_minutes, 30);
        assert_eq!(clean.active_provider, "antigravity");
        assert_eq!(clean.tray_provider, "active");
        assert_eq!(clean.custom_agy_path.as_deref(), Some("/usr/local/bin/agy"));
        assert_eq!(clean.custom_codex_path, None);
        assert_eq!(clean.custom_claude_path, None);
        assert!(!clean.show_tray_title);
        assert!(clean.pinned);
        assert!(clean.mask_account);
    }

    #[test]
    fn sanitizes_provider_fields_and_empty_paths() {
        let raw = AppSettings {
            language: "ZH-CN".to_string(),
            refresh_interval_minutes: 99,
            active_provider: "CODEX".to_string(),
            custom_agy_path: Some("   ".to_string()),
            custom_codex_path: Some("  /opt/homebrew/bin/codex  ".to_string()),
            custom_claude_path: Some("".to_string()),
            show_tray_title: true,
            tray_provider: "invalid".to_string(),
            pinned: false,
            mask_account: false,
        };
        let clean = raw.sanitize();
        assert_eq!(clean.language, "zh");
        assert_eq!(clean.refresh_interval_minutes, 0);
        assert_eq!(clean.active_provider, "codex");
        assert_eq!(clean.tray_provider, "active");
        assert_eq!(clean.custom_agy_path, None);
        assert_eq!(
            clean.custom_codex_path.as_deref(),
            Some("/opt/homebrew/bin/codex")
        );
        assert_eq!(clean.custom_claude_path, None);

        let claude_tray = AppSettings {
            tray_provider: "CLAUDE".to_string(),
            active_provider: "unknown".to_string(),
            ..AppSettings::default()
        }
        .sanitize();
        assert_eq!(claude_tray.tray_provider, "claude");
        assert_eq!(claude_tray.active_provider, "antigravity");
    }

    #[test]
    fn maps_cache_filenames_per_provider() {
        assert_eq!(cache_filename_for("antigravity"), Some("last-quota.json"));
        assert_eq!(cache_filename_for("codex"), Some("last-quota-codex.json"));
        assert_eq!(cache_filename_for("claude"), Some("last-quota-claude.json"));
        assert_eq!(cache_filename_for("unknown"), None);
    }
}
