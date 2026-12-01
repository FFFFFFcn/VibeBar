use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::alerts::{sanitize_thresholds, DEFAULT_ALERT_THRESHOLDS};
use crate::pty_quota::QuotaSnapshot;
use crate::refresh_policy::{
    normalize_random_tier, normalize_refresh_mode, ALLOWED_FIXED_INTERVALS,
    DEFAULT_FIXED_INTERVAL_MINUTES, RANDOM_TIER_BALANCED, REFRESH_MODE_FIXED, REFRESH_MODE_RANDOM,
};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppSettings {
    /// UI & tray language: "auto" (follow OS locale), "en", or "zh".
    pub language: String,
    /// Refresh strategy: "random" (default), "fixed", or "manual".
    pub refresh_mode: String,
    /// Random refresh cadence tier when `refresh_mode == "random"`:
    /// "active" (12–24m), "balanced" (20–40m, default), or "relaxed" (40–70m).
    pub random_refresh_tier: String,
    /// Fixed auto-refresh interval in minutes when `refresh_mode == "fixed"`: 15, 30, or 60.
    pub refresh_interval_minutes: u32,
    /// Optional explicit path to the official `agy` binary.
    pub custom_agy_path: Option<String>,
    /// Show compact percentage next to the macOS menu bar icon.
    pub show_tray_title: bool,
    /// Keep popover window pinned above other windows.
    pub pinned: bool,
    /// Hide account email in the UI (privacy mode for screenshots/streaming).
    pub mask_account: bool,
    /// Enable toast alerts when remaining quota drops to or below configured thresholds.
    pub low_quota_alert_enabled: bool,
    /// Remaining-percentage alert thresholds (descending, e.g. [10, 5]).
    pub alert_thresholds: Vec<u32>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            refresh_mode: REFRESH_MODE_RANDOM.to_string(),
            random_refresh_tier: RANDOM_TIER_BALANCED.to_string(),
            refresh_interval_minutes: DEFAULT_FIXED_INTERVAL_MINUTES,
            custom_agy_path: None,
            show_tray_title: true,
            pinned: false,
            mask_account: false,
            low_quota_alert_enabled: true,
            alert_thresholds: DEFAULT_ALERT_THRESHOLDS.to_vec(),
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
        self.refresh_mode = normalize_refresh_mode(&self.refresh_mode).to_string();
        self.random_refresh_tier = normalize_random_tier(&self.random_refresh_tier).to_string();
        if !ALLOWED_FIXED_INTERVALS.contains(&self.refresh_interval_minutes) {
            self.refresh_interval_minutes = DEFAULT_FIXED_INTERVAL_MINUTES;
        }
        if let Some(ref p) = self.custom_agy_path {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                self.custom_agy_path = None;
            } else {
                self.custom_agy_path = Some(trimmed.to_string());
            }
        }
        self.alert_thresholds = sanitize_thresholds(self.alert_thresholds);
        self
    }
}

/// Parse persisted settings JSON with backward-compatible migration from pre-random configs:
/// - Legacy configs lacking `refresh_mode` with an explicit fixed interval (15/30/60) keep `"fixed"`.
/// - Legacy configs lacking `refresh_mode` with `refresh_interval_minutes == 0` (old default)
///   upgrade to the new default `"random"` (`"balanced"` tier).
pub fn parse_settings_json(raw: &str) -> Option<AppSettings> {
    let val: Value = serde_json::from_str(raw).ok()?;
    let has_refresh_mode = val
        .as_object()
        .map(|obj| obj.contains_key("refresh_mode"))
        .unwrap_or(false);
    let legacy_interval = val
        .get("refresh_interval_minutes")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);

    let mut settings: AppSettings = serde_json::from_value(val).ok()?;
    if !has_refresh_mode {
        if let Some(mins) = legacy_interval {
            if ALLOWED_FIXED_INTERVALS.contains(&mins) {
                settings.refresh_mode = REFRESH_MODE_FIXED.to_string();
                settings.refresh_interval_minutes = mins;
            } else {
                settings.refresh_mode = REFRESH_MODE_RANDOM.to_string();
                settings.refresh_interval_minutes = DEFAULT_FIXED_INTERVAL_MINUTES;
            }
        }
    }
    Some(settings.sanitize())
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

fn cache_path() -> PathBuf {
    app_data_dir().join("last-quota.json")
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

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    let fallback = legacy_data_dir().join("settings.json");
    let raw = fs::read_to_string(&path).or_else(|_| fs::read_to_string(&fallback));
    raw.ok()
        .and_then(|raw| parse_settings_json(&raw))
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    write_atomic_json(&settings_path(), &json)
}

pub fn load_cached_snapshot() -> Option<QuotaSnapshot> {
    let path = cache_path();
    let fallback = legacy_data_dir().join("last-quota.json");
    let raw = fs::read_to_string(&path)
        .or_else(|_| fs::read_to_string(&fallback))
        .ok()?;
    let mut snap = serde_json::from_str::<QuotaSnapshot>(&raw).ok()?;
    snap.cached = true;
    Some(snap)
}

pub fn save_cached_snapshot(snapshot: &QuotaSnapshot) {
    if let Ok(json) = serde_json::to_string_pretty(snapshot) {
        let _ = write_atomic_json(&cache_path(), &json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refresh_policy::{RANDOM_TIER_ACTIVE, REFRESH_MODE_MANUAL};

    #[test]
    fn default_settings_use_balanced_random_mode() {
        let s = AppSettings::default();
        assert_eq!(s.refresh_mode, REFRESH_MODE_RANDOM);
        assert_eq!(s.random_refresh_tier, RANDOM_TIER_BALANCED);
        assert_eq!(s.refresh_interval_minutes, 30);
        assert!(s.low_quota_alert_enabled);
        assert_eq!(s.alert_thresholds, vec![10, 5]);
    }

    #[test]
    fn migrates_legacy_settings_cleanly() {
        // Legacy default (0 = manual) upgrades to new default random mode
        let legacy_default = r#"{"language":"zh","refresh_interval_minutes":0}"#;
        let parsed = parse_settings_json(legacy_default).unwrap();
        assert_eq!(parsed.language, "zh");
        assert_eq!(parsed.refresh_mode, REFRESH_MODE_RANDOM);
        assert_eq!(parsed.random_refresh_tier, RANDOM_TIER_BALANCED);
        assert_eq!(parsed.refresh_interval_minutes, 30);
        assert!(parsed.low_quota_alert_enabled);
        assert_eq!(parsed.alert_thresholds, vec![10, 5]);

        // Legacy explicit fixed interval (15/30/60) stays fixed with that interval
        let legacy_fixed = r#"{"language":"en","refresh_interval_minutes":15}"#;
        let parsed = parse_settings_json(legacy_fixed).unwrap();
        assert_eq!(parsed.refresh_mode, REFRESH_MODE_FIXED);
        assert_eq!(parsed.refresh_interval_minutes, 15);

        // Explicit manual mode is preserved
        let explicit_manual =
            r#"{"refresh_mode":"manual","random_refresh_tier":"active","refresh_interval_minutes":60}"#;
        let parsed = parse_settings_json(explicit_manual).unwrap();
        assert_eq!(parsed.refresh_mode, REFRESH_MODE_MANUAL);
        assert_eq!(parsed.random_refresh_tier, RANDOM_TIER_ACTIVE);
        assert_eq!(parsed.refresh_interval_minutes, 60);
    }

    #[test]
    fn sanitizes_invalid_values() {
        let bad = AppSettings {
            language: "fr".to_string(),
            refresh_mode: "turbo".to_string(),
            random_refresh_tier: "instant".to_string(),
            refresh_interval_minutes: 5,
            custom_agy_path: Some("   ".to_string()),
            alert_thresholds: vec![0, 99],
            ..AppSettings::default()
        }
        .sanitize();
        assert_eq!(bad.language, "auto");
        assert_eq!(bad.refresh_mode, REFRESH_MODE_RANDOM);
        assert_eq!(bad.random_refresh_tier, RANDOM_TIER_BALANCED);
        assert_eq!(bad.refresh_interval_minutes, 30);
        assert_eq!(bad.custom_agy_path, None);
        assert_eq!(bad.alert_thresholds, vec![10, 5]);
    }
}
