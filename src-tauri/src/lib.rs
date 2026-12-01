mod claude_quota;
mod codex_quota;
mod pty_quota;
mod storage;
mod token_usage;

use chrono::{DateTime, Utc};
use pty_quota::QuotaSnapshot;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use storage::{
    AppSettings, ALL_PROVIDERS, PROVIDER_ANTIGRAVITY, PROVIDER_CLAUDE, PROVIDER_CODEX,
};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewWindow, WindowEvent,
};
use token_usage::LocalTokenUsageReport;

const TRAY_ID: &str = "main-tray";
const GITHUB_REPO_URL: &str = "https://github.com/NanmiCoder/agy-usage";
const MANUAL_DEBOUNCE_SECS: u64 = 10;
const AUTO_COOLDOWN_SECS: u64 = 60;
const QUERY_TIMEOUT_SECS: u64 = 22;
const BLUR_TOGGLE_SUPPRESS_MS: u64 = 450;
const SHOW_BLUR_GRACE_MS: u64 = 280;

#[derive(Debug, Clone, Serialize)]
pub struct ProviderQuotaState {
    pub provider: String,
    pub snapshot: Option<QuotaSnapshot>,
    pub refreshing: bool,
    pub last_error: Option<String>,
    pub cooldown_remaining_secs: Option<u64>,
    pub detected_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateSnapshot {
    pub active_provider: String,
    pub providers: BTreeMap<String, ProviderQuotaState>,
    pub snapshot: Option<QuotaSnapshot>,
    pub settings: AppSettings,
    pub resolved_language: String,
    pub refreshing: bool,
    pub last_error: Option<String>,
    pub cooldown_remaining_secs: Option<u64>,
    pub agy_detected_path: Option<String>,
}

#[derive(Default)]
struct ProviderRuntimeState {
    snapshot: Option<QuotaSnapshot>,
    refreshing: bool,
    last_error: Option<String>,
    cooldown_remaining_secs: Option<u64>,
    last_live_fetch: Option<Instant>,
    last_live_fetch_utc: Option<DateTime<Utc>>,
    last_attempt_utc: Option<DateTime<Utc>>,
}

struct SharedState {
    providers: BTreeMap<String, ProviderRuntimeState>,
    settings: AppSettings,
    last_auto_sweep_utc: Option<DateTime<Utc>>,
    last_blur_hide: Option<Instant>,
    last_show_at: Option<Instant>,
    /// Incremented ONLY when `refresh_interval_minutes` changes.
    schedule_epoch: u64,
}

fn detect_system_language() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_default();
    if locale.to_ascii_lowercase().starts_with("zh") {
        "zh"
    } else {
        "en"
    }
}

fn resolve_language(pref: &str, system_lang: &str) -> &'static str {
    match pref.trim().to_ascii_lowercase().as_str() {
        "zh" => "zh",
        "en" => "en",
        _ => {
            if system_lang.to_ascii_lowercase().starts_with("zh") {
                "zh"
            } else {
                "en"
            }
        }
    }
}

fn detect_provider_binary(provider: &str, settings: &AppSettings) -> Option<String> {
    let found = match provider {
        PROVIDER_ANTIGRAVITY => {
            pty_quota::find_agy_binary(settings.custom_agy_path.as_deref()).ok()
        }
        PROVIDER_CODEX => {
            codex_quota::find_codex_binary(settings.custom_codex_path.as_deref()).ok()
        }
        PROVIDER_CLAUDE => {
            claude_quota::find_claude_binary(settings.custom_claude_path.as_deref()).ok()
        }
        _ => None,
    };
    found.map(|p| p.to_string_lossy().into_owned())
}

fn choose_default_provider(
    settings_exists: bool,
    configured_provider: &str,
    agy_detected: bool,
    codex_detected: bool,
    claude_detected: bool,
) -> &'static str {
    if settings_exists {
        return storage::normalize_provider(configured_provider);
    }
    if agy_detected {
        PROVIDER_ANTIGRAVITY
    } else if codex_detected {
        PROVIDER_CODEX
    } else if claude_detected {
        PROVIDER_CLAUDE
    } else {
        PROVIDER_ANTIGRAVITY
    }
}

fn provider_display_name(provider: &str) -> &'static str {
    match provider {
        PROVIDER_CODEX => "Codex",
        PROVIDER_CLAUDE => "Claude Code",
        _ => "Antigravity",
    }
}

fn resolve_tray_provider(settings: &AppSettings) -> &'static str {
    match storage::normalize_tray_provider(&settings.tray_provider) {
        PROVIDER_ANTIGRAVITY => PROVIDER_ANTIGRAVITY,
        PROVIDER_CODEX => PROVIDER_CODEX,
        PROVIDER_CLAUDE => PROVIDER_CLAUDE,
        _ => storage::normalize_provider(&settings.active_provider),
    }
}

#[derive(Clone)]
struct AppStateHandle {
    inner: Arc<(Mutex<SharedState>, Condvar)>,
    settings_io_lock: Arc<Mutex<()>>,
}

impl AppStateHandle {
    fn new(initial: SharedState) -> Self {
        Self {
            inner: Arc::new((Mutex::new(initial), Condvar::new())),
            settings_io_lock: Arc::new(Mutex::new(())),
        }
    }

    fn effective_lang(&self) -> &'static str {
        let pref = self.inner.0.lock().unwrap().settings.language.clone();
        resolve_language(&pref, detect_system_language())
    }

    fn view(&self) -> AppStateSnapshot {
        // Clone state and drop mutex BEFORE scanning PATH on disk.
        let (settings, raw_providers) = {
            let guard = self.inner.0.lock().unwrap();
            let mut cloned = BTreeMap::new();
            for &id in ALL_PROVIDERS {
                if let Some(st) = guard.providers.get(id) {
                    cloned.insert(
                        id.to_string(),
                        (
                            st.snapshot.clone(),
                            st.refreshing,
                            st.last_error.clone(),
                            st.cooldown_remaining_secs,
                        ),
                    );
                } else {
                    cloned.insert(id.to_string(), (None, false, None, None));
                }
            }
            (guard.settings.clone(), cloned)
        };

        let resolved_language =
            resolve_language(&settings.language, detect_system_language()).to_string();
        let active_provider = storage::normalize_provider(&settings.active_provider).to_string();

        let mut providers = BTreeMap::new();
        for &id in ALL_PROVIDERS {
            let (snapshot, refreshing, last_error, cooldown_remaining_secs) = raw_providers
                .get(id)
                .cloned()
                .unwrap_or((None, false, None, None));
            let detected_path = detect_provider_binary(id, &settings);
            providers.insert(
                id.to_string(),
                ProviderQuotaState {
                    provider: id.to_string(),
                    snapshot,
                    refreshing,
                    last_error,
                    cooldown_remaining_secs,
                    detected_path,
                },
            );
        }

        let active = providers
            .get(&active_provider)
            .cloned()
            .unwrap_or(ProviderQuotaState {
                provider: active_provider.clone(),
                snapshot: None,
                refreshing: false,
                last_error: None,
                cooldown_remaining_secs: None,
                detected_path: None,
            });
        let agy_detected_path = providers
            .get(PROVIDER_ANTIGRAVITY)
            .and_then(|p| p.detected_path.clone());

        AppStateSnapshot {
            active_provider,
            providers,
            snapshot: active.snapshot,
            settings,
            resolved_language,
            refreshing: active.refreshing,
            last_error: active.last_error,
            cooldown_remaining_secs: active.cooldown_remaining_secs,
            agy_detected_path,
        }
    }
}

fn compact_group_tag(provider: &str, group_name: &str) -> String {
    let trimmed = group_name.trim();
    let upper = trimmed.to_ascii_uppercase();
    match provider {
        PROVIDER_CODEX => {
            if upper.is_empty() || upper == "CODEX" || upper == "CODEX MODELS" {
                "Codex".to_string()
            } else {
                trimmed.to_string()
            }
        }
        PROVIDER_CLAUDE => {
            if upper.is_empty()
                || upper == "CLAUDE"
                || upper == "CLAUDE MODELS"
                || upper == "ALL MODELS"
            {
                "Claude".to_string()
            } else if upper.contains("SONNET") {
                "Claude Sonnet".to_string()
            } else if upper.contains("OPUS") {
                "Claude Opus".to_string()
            } else {
                trimmed.to_string()
            }
        }
        _ => {
            if upper.contains("GEMINI") {
                "Gemini".to_string()
            } else if upper.contains("CLAUDE") {
                "Claude/GPT".to_string()
            } else {
                trimmed.to_string()
            }
        }
    }
}

fn format_snapshot_parts(snapshot: &QuotaSnapshot) -> (Option<String>, Vec<String>) {
    let provider = storage::normalize_provider(&snapshot.provider);
    let mut parts: Vec<String> = Vec::new();
    let mut short_title: Option<String> = None;

    for g in &snapshot.groups {
        let tag = compact_group_tag(provider, &g.name);

        if short_title.is_none()
            && provider == PROVIDER_ANTIGRAVITY
            && g.name.to_ascii_uppercase().contains("GEMINI")
        {
            if let Some(w) = g.five_hour.as_ref().or(g.weekly.as_ref()) {
                short_title = Some(format!(" {}%", w.remaining_percent.round() as i64));
            }
        }

        match (g.five_hour.as_ref(), g.weekly.as_ref()) {
            (Some(w5), Some(w7)) => parts.push(format!(
                "{tag} 5h:{:.0}% 7d:{:.0}%",
                w5.remaining_percent, w7.remaining_percent
            )),
            (Some(w5), None) => parts.push(format!("{tag} 5h:{:.0}%", w5.remaining_percent)),
            (None, Some(w7)) => parts.push(format!("{tag} 7d:{:.0}%", w7.remaining_percent)),
            (None, None) => {}
        }
    }

    if short_title.is_none() {
        if let Some(first_pct) = snapshot
            .groups
            .iter()
            .find_map(|g| g.five_hour.as_ref().or(g.weekly.as_ref()))
            .map(|w| w.remaining_percent.round() as i64)
        {
            short_title = Some(format!(" {first_pct}%"));
        }
    }

    (short_title, parts)
}

fn format_tray_summary(snapshot: &QuotaSnapshot) -> (Option<String>, String) {
    let provider = storage::normalize_provider(&snapshot.provider);
    let (short_title, parts) = format_snapshot_parts(snapshot);
    let tooltip = if parts.is_empty() {
        if let Some(ref plan) = snapshot.plan {
            format!("AgyUsage · {} ({plan})", provider_display_name(provider))
        } else {
            format!(
                "AgyUsage · {} Official CLI",
                provider_display_name(provider)
            )
        }
    } else {
        format!("AgyUsage · {}", parts.join(" | "))
    };
    (short_title, tooltip)
}

fn format_multi_provider_tray(
    primary_provider: &str,
    snapshots: &BTreeMap<String, Option<QuotaSnapshot>>,
) -> (Option<String>, Option<String>) {
    let mut present: Vec<(&str, &QuotaSnapshot)> = Vec::new();
    if let Some(Some(snap)) = snapshots.get(primary_provider) {
        present.push((primary_provider, snap));
    }
    for &p in ALL_PROVIDERS {
        if p != primary_provider {
            if let Some(Some(snap)) = snapshots.get(p) {
                present.push((p, snap));
            }
        }
    }

    if present.is_empty() {
        return (None, None);
    }

    if present.len() == 1 {
        let (only_key, snap) = present[0];
        let (title, tooltip) = format_tray_summary(snap);
        let primary_title = if only_key == primary_provider {
            title
        } else {
            None
        };
        return (primary_title, Some(tooltip));
    }

    let primary_title = present
        .first()
        .filter(|(k, _)| *k == primary_provider)
        .and_then(|(_, snap)| format_snapshot_parts(snap).0);

    let mut all_parts: Vec<String> = Vec::new();
    for (key, snap) in present {
        let (_, parts) = format_snapshot_parts(snap);
        if !parts.is_empty() {
            all_parts.extend(parts);
        } else if let Some(ref plan) = snap.plan {
            all_parts.push(format!("{} ({plan})", provider_display_name(key)));
        }
    }

    let tooltip = if all_parts.is_empty() {
        "AgyUsage · Official CLIs".to_string()
    } else {
        format!("AgyUsage · {}", all_parts.join(" | "))
    };
    (primary_title, Some(tooltip))
}

fn build_tray_menu<R: tauri::Runtime, M: Manager<R>>(
    manager: &M,
    lang: &str,
) -> tauri::Result<Menu<R>> {
    let is_zh = lang == "zh";
    let toggle_label = if is_zh { "显示 / 隐藏面板" } else { "Show / Hide Panel" };
    let refresh_label = if is_zh { "立即刷新额度" } else { "Refresh Quota Now" };
    let refresh_all_label = if is_zh { "刷新全部 CLI" } else { "Refresh All CLIs" };
    let quit_label = if is_zh { "退出 AgyUsage" } else { "Quit AgyUsage" };

    let toggle_i = MenuItem::with_id(manager, "toggle", toggle_label, true, None::<&str>)?;
    let refresh_i = MenuItem::with_id(manager, "refresh", refresh_label, true, None::<&str>)?;
    let refresh_all_i =
        MenuItem::with_id(manager, "refresh_all", refresh_all_label, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(manager)?;
    let quit_i = MenuItem::with_id(manager, "quit", quit_label, true, None::<&str>)?;
    Menu::with_items(manager, &[&toggle_i, &refresh_i, &refresh_all_i, &sep, &quit_i])
}

fn update_tray_appearance(app: &AppHandle, state: &AppStateHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let lang = state.effective_lang();
    let is_zh = lang == "zh";
    let (show_title, tray_provider, primary_refreshing, snapshots) = {
        let guard = state.inner.0.lock().unwrap();
        let tray_prov = resolve_tray_provider(&guard.settings);
        let refreshing = guard
            .providers
            .get(tray_prov)
            .map(|p| p.refreshing)
            .unwrap_or(false);
        let mut snaps = BTreeMap::new();
        for &id in ALL_PROVIDERS {
            snaps.insert(
                id.to_string(),
                guard.providers.get(id).and_then(|p| p.snapshot.clone()),
            );
        }
        (guard.settings.show_tray_title, tray_prov, refreshing, snaps)
    };

    if primary_refreshing {
        let name = provider_display_name(tray_provider);
        let tip = if is_zh {
            format!("AgyUsage · 正在通过官方 {name} CLI 查询额度…")
        } else {
            format!("AgyUsage · Querying official {name} CLI…")
        };
        let _ = tray.set_tooltip(Some(&tip));
        #[cfg(target_os = "macos")]
        {
            if show_title {
                let _ = tray.set_title(Some(" …"));
            } else {
                let _ = tray.set_title(Some(""));
            }
        }
        return;
    }

    let (title, tooltip) = format_multi_provider_tray(tray_provider, &snapshots);
    if let Some(tip) = tooltip {
        let _ = tray.set_tooltip(Some(&tip));
        #[cfg(target_os = "macos")]
        {
            if show_title {
                let _ = tray.set_title(title.as_deref().or(Some("")));
            } else {
                let _ = tray.set_title(Some(""));
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = title;
    } else {
        let tip = if is_zh {
            "AgyUsage · 点击通过官方 CLI 查看额度与本地用量"
        } else {
            "AgyUsage · Click to check quota & local token usage"
        };
        let _ = tray.set_tooltip(Some(tip));
        #[cfg(target_os = "macos")]
        let _ = tray.set_title(Some(""));
    }
}

fn emit_state(app: &AppHandle, state: &AppStateHandle) {
    let payload = state.view();
    let _ = app.emit("quota-state-updated", &payload);
    update_tray_appearance(app, state);
}

/// RAII guard ensuring `entry.refreshing` is always cleared even if the worker
/// thread unwinds unexpectedly before normal completion.
struct RefreshingResetGuard {
    app: AppHandle,
    state: AppStateHandle,
    provider_id: &'static str,
    disarmed: bool,
}

impl RefreshingResetGuard {
    fn new(app: AppHandle, state: AppStateHandle, provider_id: &'static str) -> Self {
        Self {
            app,
            state,
            provider_id,
            disarmed: false,
        }
    }

    fn disarm(&mut self) {
        self.disarmed = true;
    }
}

impl Drop for RefreshingResetGuard {
    fn drop(&mut self) {
        if self.disarmed {
            return;
        }
        {
            let mut guard = match self.state.inner.0.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let entry = guard
                .providers
                .entry(self.provider_id.to_string())
                .or_default();
            entry.refreshing = false;
            entry.cooldown_remaining_secs = None;
            if entry.last_error.is_none() {
                entry.last_error = Some(format!(
                    "Unexpected internal error while refreshing {} quota.",
                    provider_display_name(self.provider_id)
                ));
            }
        }
        emit_state(&self.app, &self.state);
    }
}

/// Core per-provider single-flight refresh runner with anti-spam cooldown protection.
/// Refreshing one provider never blocks or collides with another provider.
fn trigger_refresh_provider(app: AppHandle, state: AppStateHandle, provider: &str, force: bool) {
    let provider_id = storage::normalize_provider(provider);
    let custom_path = {
        let mut guard = state.inner.0.lock().unwrap();
        let custom_path = match provider_id {
            PROVIDER_CODEX => guard.settings.custom_codex_path.clone(),
            PROVIDER_CLAUDE => guard.settings.custom_claude_path.clone(),
            _ => guard.settings.custom_agy_path.clone(),
        };
        let entry = guard
            .providers
            .entry(provider_id.to_string())
            .or_default();

        if entry.refreshing {
            return;
        }
        let min_gap = Duration::from_secs(if force {
            MANUAL_DEBOUNCE_SECS
        } else {
            AUTO_COOLDOWN_SECS
        });
        if let Some(last) = entry.last_live_fetch {
            let elapsed = last.elapsed();
            if elapsed < min_gap && entry.snapshot.is_some() {
                if force {
                    let wait_s = (min_gap - elapsed).as_secs().max(1);
                    entry.cooldown_remaining_secs = Some(wait_s);
                }
                drop(guard);
                emit_state(&app, &state);
                return;
            }
        }
        entry.refreshing = true;
        entry.last_error = None;
        entry.cooldown_remaining_secs = None;
        entry.last_attempt_utc = Some(Utc::now());
        custom_path
    };

    emit_state(&app, &state);

    thread::spawn(move || {
        let mut reset_guard = RefreshingResetGuard::new(app.clone(), state.clone(), provider_id);
        let timeout = Duration::from_secs(QUERY_TIMEOUT_SECS);
        let res = match provider_id {
            PROVIDER_CODEX => codex_quota::fetch_live_quota(custom_path.as_deref(), timeout),
            PROVIDER_CLAUDE => claude_quota::fetch_live_quota(custom_path.as_deref(), timeout),
            _ => pty_quota::fetch_live_quota(custom_path.as_deref(), timeout),
        };

        {
            let mut guard = state.inner.0.lock().unwrap();
            let entry = guard
                .providers
                .entry(provider_id.to_string())
                .or_default();
            entry.refreshing = false;
            entry.cooldown_remaining_secs = None;
            match res {
                Ok(mut snapshot) => {
                    snapshot.provider = provider_id.to_string();
                    storage::save_cached_snapshot_for(provider_id, &snapshot);
                    entry.snapshot = Some(snapshot);
                    entry.last_error = None;
                    entry.last_live_fetch = Some(Instant::now());
                    entry.last_live_fetch_utc = Some(Utc::now());
                }
                Err(err) => {
                    entry.last_error = Some(err);
                }
            }
        }

        reset_guard.disarm();
        emit_state(&app, &state);
    });
}

fn trigger_refresh_all_detected(app: AppHandle, state: AppStateHandle, force: bool) {
    let settings = {
        let guard = state.inner.0.lock().unwrap();
        guard.settings.clone()
    };

    let mut triggered_any = false;
    for &provider in ALL_PROVIDERS {
        if detect_provider_binary(provider, &settings).is_some() {
            triggered_any = true;
            trigger_refresh_provider(app.clone(), state.clone(), provider, force);
        }
    }

    if !triggered_any && force {
        trigger_refresh_provider(app, state, &settings.active_provider, true);
    }
}

fn find_monitor_for_tray(
    window: &WebviewWindow,
    tray_rect: &tauri::Rect,
) -> Option<tauri::Monitor> {
    if let Ok(monitors) = window.available_monitors() {
        for m in monitors {
            let scale = m.scale_factor();
            let pos = tray_rect.position.to_physical::<i32>(scale);
            let m_pos = m.position();
            let m_size = m.size();
            let in_x = pos.x >= m_pos.x && pos.x < m_pos.x + m_size.width as i32;
            let in_y = pos.y >= m_pos.y && pos.y < m_pos.y + m_size.height as i32;
            if in_x && in_y {
                return Some(m);
            }
        }
    }
    window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
}

fn position_popover_near_tray(window: &WebviewWindow, tray_rect: &tauri::Rect) {
    let monitor = find_monitor_for_tray(window, tray_rect);
    let scale = monitor
        .as_ref()
        .map(|m| m.scale_factor())
        .or_else(|| window.scale_factor().ok())
        .unwrap_or(1.0);

    let tray_pos = tray_rect.position.to_physical::<i32>(scale);
    let tray_size = tray_rect.size.to_physical::<u32>(scale);

    // Some Linux tray backends (ksni) report an empty (0,0,0,0) rect; keep current/centered position.
    if tray_pos.x == 0 && tray_pos.y == 0 && tray_size.width == 0 && tray_size.height == 0 {
        return;
    }

    let Ok(win_size) = window.outer_size() else {
        return;
    };
    let current_scale = window.scale_factor().unwrap_or(scale);
    let ratio = if current_scale > 0.0 {
        scale / current_scale
    } else {
        1.0
    };
    let win_w = (win_size.width as f64 * ratio).round() as i32;
    let win_h = (win_size.height as f64 * ratio).round() as i32;
    let gap = (8.0 * scale).round() as i32;

    let mut x = tray_pos.x + (tray_size.width as i32 / 2) - (win_w / 2);
    let mut y = tray_pos.y + tray_size.height as i32 + gap;

    if let Some(m) = monitor {
        let m_pos = m.position();
        let m_size = m.size();
        let min_x = m_pos.x + gap;
        let max_x = m_pos.x + m_size.width as i32 - win_w - gap;
        if max_x >= min_x {
            x = x.clamp(min_x, max_x);
        }
        // If tray sits at the bottom (Windows taskbar / bottom Linux panel), open upward.
        let max_y = m_pos.y + m_size.height as i32 - win_h - gap;
        if y > max_y {
            y = (tray_pos.y - win_h - gap).max(m_pos.y + gap);
        }
    }

    let target = PhysicalPosition::new(x, y);
    if window.outer_position().ok() != Some(target) {
        let _ = window.set_position(target);
    }
}

fn reveal_window(window: &WebviewWindow, state: &AppStateHandle) {
    {
        let mut guard = state.inner.0.lock().unwrap();
        guard.last_show_at = Some(Instant::now());
        guard.last_blur_hide = None;
    }
    let _ = window.show();
    let _ = window.set_focus();
}

fn toggle_popover(app: &AppHandle, state: &AppStateHandle, tray_rect: Option<tauri::Rect>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    if visible {
        let _ = window.hide();
        return;
    }

    // Prevent blur→click race: if clicking the tray icon just blurred & hid the unpinned
    // popover milliseconds ago, treat this click as "close" instead of immediately re-opening.
    {
        let mut guard = state.inner.0.lock().unwrap();
        if let Some(ts) = guard.last_blur_hide.take() {
            if ts.elapsed() < Duration::from_millis(BLUR_TOGGLE_SUPPRESS_MS) {
                return;
            }
        }
    }

    if let Some(rect) = tray_rect {
        position_popover_near_tray(&window, &rect);
    }
    reveal_window(&window, state);
}

/// Resolve the wall-clock anchor for the low-frequency auto-refresh scheduler.
/// When no prior sweep, attempt, live fetch, or cached snapshot timestamp exists,
/// persist `now` into `last_auto_sweep_utc` once so subsequent 60s wakeups advance
/// elapsed time instead of perpetually resetting the deadline.
fn resolve_scheduler_anchor(
    last_auto_sweep_utc: &mut Option<DateTime<Utc>>,
    providers: &BTreeMap<String, ProviderRuntimeState>,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let latest_provider_utc = providers
        .values()
        .filter_map(|p| {
            p.last_attempt_utc.or(p.last_live_fetch_utc).or_else(|| {
                p.snapshot
                    .as_ref()
                    .and_then(|s| DateTime::parse_from_rfc3339(&s.fetched_at).ok())
                    .map(|dt| dt.with_timezone(&Utc))
            })
        })
        .max();

    match (*last_auto_sweep_utc).max(latest_provider_utc) {
        Some(ts) => ts,
        None => {
            *last_auto_sweep_utc = Some(now);
            now
        }
    }
}

/// Condvar-driven low-frequency scheduler:
/// - Zero wakeups (0% CPU) in default manual mode (`interval == 0`).
/// - Uses wall-clock `Utc::now()` so waking from laptop sleep catches overdue intervals.
/// - Refreshes all detected providers in parallel while respecting each provider's cooldown.
fn start_low_freq_scheduler(app: AppHandle, state: AppStateHandle) {
    thread::spawn(move || {
        let (lock, cvar) = &*state.inner;
        let mut guard = lock.lock().unwrap();
        loop {
            let interval_mins = guard.settings.refresh_interval_minutes;
            let epoch = guard.schedule_epoch;

            if interval_mins == 0 {
                guard = cvar.wait(guard).unwrap();
                continue;
            }

            let target_secs = i64::from(interval_mins) * 60;
            let now = Utc::now();
            let last_utc = {
                let SharedState {
                    last_auto_sweep_utc,
                    providers,
                    ..
                } = &mut *guard;
                resolve_scheduler_anchor(last_auto_sweep_utc, providers, now)
            };

            let elapsed_secs = (Utc::now() - last_utc).num_seconds().max(0);
            let wait_secs = (target_secs - elapsed_secs).max(0) as u64;

            if wait_secs > 0 {
                // Cap wait slice at 60s so wall-clock sleep/wake drift is detected promptly.
                let slice = Duration::from_secs(wait_secs.min(60));
                let (next_guard, _) = cvar.wait_timeout(guard, slice).unwrap();
                guard = next_guard;
                if guard.schedule_epoch != epoch {
                    continue;
                }
                // Re-evaluate wall-clock deadline on wakeup
                let now_elapsed = (Utc::now() - last_utc).num_seconds().max(0);
                if now_elapsed < target_secs {
                    continue;
                }
            }

            guard.last_auto_sweep_utc = Some(Utc::now());
            drop(guard);
            trigger_refresh_all_detected(app.clone(), state.clone(), false);
            // Brief settle before re-acquiring lock
            thread::sleep(Duration::from_secs(2));
            guard = lock.lock().unwrap();
        }
    });
}

#[tauri::command]
fn get_state(state: State<'_, AppStateHandle>) -> AppStateSnapshot {
    state.view()
}

#[tauri::command]
fn refresh_quota(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    provider: Option<String>,
    force: Option<bool>,
) -> AppStateSnapshot {
    let target = provider.unwrap_or_else(|| {
        state
            .inner
            .0
            .lock()
            .unwrap()
            .settings
            .active_provider
            .clone()
    });
    trigger_refresh_provider(app, state.inner().clone(), &target, force.unwrap_or(true));
    state.view()
}

#[tauri::command]
fn refresh_all_quotas(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    force: Option<bool>,
) -> AppStateSnapshot {
    trigger_refresh_all_detected(app, state.inner().clone(), force.unwrap_or(true));
    state.view()
}

#[tauri::command]
fn set_active_provider(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    provider: String,
) -> Result<AppStateSnapshot, String> {
    let _io_guard = state.settings_io_lock.lock().unwrap();
    let normalized = storage::normalize_provider(&provider).to_string();

    let updated = {
        let mut guard = state.inner.0.lock().unwrap();
        guard.settings.active_provider = normalized;
        guard.settings.clone().sanitize()
    };
    storage::save_settings(&updated)?;
    emit_state(&app, state.inner());
    Ok(state.view())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn update_settings(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    settings: Option<AppSettings>,
    language: Option<String>,
    refresh_interval_minutes: Option<u32>,
    custom_agy_path: Option<String>,
    custom_codex_path: Option<String>,
    custom_claude_path: Option<String>,
    show_tray_title: Option<bool>,
    pinned: Option<bool>,
    mask_account: Option<bool>,
    tray_provider: Option<String>,
    active_provider: Option<String>,
) -> Result<AppStateSnapshot, String> {
    // Serialize file persistence and in-memory mutation so rapid toggles cannot race.
    let _io_guard = state.settings_io_lock.lock().unwrap();

    let clean = if let Some(full) = settings {
        full.sanitize()
    } else {
        let current = state.inner.0.lock().unwrap().settings.clone();
        let is_full_flat_payload = language.is_some()
            && refresh_interval_minutes.is_some()
            && show_tray_title.is_some()
            && mask_account.is_some();

        let merged = AppSettings {
            language: language.unwrap_or(current.language),
            refresh_interval_minutes: refresh_interval_minutes
                .unwrap_or(current.refresh_interval_minutes),
            active_provider: active_provider.unwrap_or(current.active_provider),
            custom_agy_path: if is_full_flat_payload {
                custom_agy_path
            } else {
                custom_agy_path.or(current.custom_agy_path)
            },
            custom_codex_path: if is_full_flat_payload {
                custom_codex_path
            } else {
                custom_codex_path.or(current.custom_codex_path)
            },
            custom_claude_path: if is_full_flat_payload {
                custom_claude_path
            } else {
                custom_claude_path.or(current.custom_claude_path)
            },
            show_tray_title: show_tray_title.unwrap_or(current.show_tray_title),
            tray_provider: tray_provider.unwrap_or(current.tray_provider),
            pinned: pinned.unwrap_or(current.pinned),
            mask_account: mask_account.unwrap_or(current.mask_account),
        };
        merged.sanitize()
    };

    storage::save_settings(&clean)?;

    let pinned_val = clean.pinned;
    let (notify_scheduler, lang_changed, pinned_changed) = {
        let mut guard = state.inner.0.lock().unwrap();
        let interval_changed =
            guard.settings.refresh_interval_minutes != clean.refresh_interval_minutes;
        let agy_path_changed = guard.settings.custom_agy_path != clean.custom_agy_path;
        let codex_path_changed = guard.settings.custom_codex_path != clean.custom_codex_path;
        let claude_path_changed = guard.settings.custom_claude_path != clean.custom_claude_path;
        let lang_changed = guard.settings.language != clean.language;
        let pinned_changed = guard.settings.pinned != clean.pinned;

        guard.settings = clean;
        for (provider_id, changed) in [
            (PROVIDER_ANTIGRAVITY, agy_path_changed),
            (PROVIDER_CODEX, codex_path_changed),
            (PROVIDER_CLAUDE, claude_path_changed),
        ] {
            if let Some(entry) = guard.providers.get_mut(provider_id) {
                entry.cooldown_remaining_secs = None;
                if changed {
                    // Allow immediate manual refresh after changing a custom binary path.
                    entry.last_live_fetch = None;
                }
            }
        }
        if interval_changed {
            guard.schedule_epoch = guard.schedule_epoch.wrapping_add(1);
        }
        (interval_changed, lang_changed, pinned_changed)
    };

    if notify_scheduler {
        state.inner.1.notify_all();
    }

    if lang_changed {
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            if let Ok(menu) = build_tray_menu(&app, state.effective_lang()) {
                let _ = tray.set_menu(Some(menu));
            }
        }
    }

    if pinned_changed {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.set_always_on_top(pinned_val);
        }
    }

    emit_state(&app, state.inner());
    Ok(state.view())
}

#[tauri::command]
async fn get_local_token_usage(provider: Option<String>) -> Result<LocalTokenUsageReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        token_usage::scan_local_token_usage_for(provider.as_deref())
    })
    .await
    .map_err(|e| format!("Local token scan task failed: {e}"))
}

#[tauri::command]
async fn scan_token_usage(provider: Option<String>) -> Result<LocalTokenUsageReport, String> {
    get_local_token_usage(provider).await
}

#[tauri::command]
fn open_github_repo() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(GITHUB_REPO_URL)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", GITHUB_REPO_URL])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(GITHUB_REPO_URL)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }
}

#[tauri::command]
fn show_main_window(app: AppHandle, state: State<'_, AppStateHandle>) {
    if let Some(window) = app.get_webview_window("main") {
        if !window.is_visible().unwrap_or(false) {
            reveal_window(&window, state.inner());
        }
    }
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

pub fn run_statusline_capture_if_requested() -> bool {
    pty_quota::run_statusline_capture_if_requested()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let settings_existed = storage::settings_file_exists();
    let mut initial_settings = storage::load_settings();
    if !settings_existed {
        let agy_detected = detect_provider_binary(PROVIDER_ANTIGRAVITY, &initial_settings).is_some();
        let codex_detected = detect_provider_binary(PROVIDER_CODEX, &initial_settings).is_some();
        let claude_detected = detect_provider_binary(PROVIDER_CLAUDE, &initial_settings).is_some();
        initial_settings.active_provider = choose_default_provider(
            false,
            &initial_settings.active_provider,
            agy_detected,
            codex_detected,
            claude_detected,
        )
        .to_string();
    }

    let mut initial_providers = BTreeMap::new();
    let mut latest_cached_utc: Option<DateTime<Utc>> = None;
    for &provider_id in ALL_PROVIDERS {
        let cached = storage::load_cached_snapshot_for(provider_id);
        let cached_utc = cached
            .as_ref()
            .and_then(|s| DateTime::parse_from_rfc3339(&s.fetched_at).ok())
            .map(|dt| dt.with_timezone(&Utc));
        if let Some(ts) = cached_utc {
            latest_cached_utc = Some(match latest_cached_utc {
                Some(prev) if prev > ts => prev,
                _ => ts,
            });
        }
        initial_providers.insert(
            provider_id.to_string(),
            ProviderRuntimeState {
                snapshot: cached,
                refreshing: false,
                last_error: None,
                cooldown_remaining_secs: None,
                last_live_fetch: None,
                last_live_fetch_utc: cached_utc,
                last_attempt_utc: None,
            },
        );
    }

    let initial_pinned = initial_settings.pinned;

    let shared = AppStateHandle::new(SharedState {
        providers: initial_providers,
        settings: initial_settings,
        last_auto_sweep_utc: latest_cached_utc,
        last_blur_hide: None,
        last_show_at: None,
        schedule_epoch: 0,
    });

    tauri::Builder::default()
        .manage(shared.clone())
        .setup(move |app| {
            // Hide Dock icon on macOS so it behaves like a pure menu bar utility
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(initial_pinned);
                let state_for_blur = shared.clone();
                let win_clone = window.clone();
                window.on_window_event(move |event| match event {
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                    WindowEvent::Focused(false) => {
                        if !win_clone.is_visible().unwrap_or(false) {
                            return;
                        }
                        let should_hide = {
                            let guard = state_for_blur.inner.0.lock().unwrap();
                            if guard.settings.pinned {
                                false
                            } else if let Some(shown) = guard.last_show_at {
                                shown.elapsed() >= Duration::from_millis(SHOW_BLUR_GRACE_MS)
                            } else {
                                true
                            }
                        };
                        if !should_hide {
                            return;
                        }

                        #[cfg(target_os = "windows")]
                        {
                            // Windows WebView2 COM LostFocus can fire transiently during taskbar /
                            // overflow handoff; verify focus stays lost before auto-hiding.
                            let win_deferred = win_clone.clone();
                            let state_deferred = state_for_blur.clone();
                            thread::spawn(move || {
                                thread::sleep(Duration::from_millis(90));
                                if !win_deferred.is_visible().unwrap_or(false)
                                    || win_deferred.is_focused().unwrap_or(false)
                                {
                                    return;
                                }
                                let mut guard = state_deferred.inner.0.lock().unwrap();
                                if guard.settings.pinned {
                                    return;
                                }
                                if let Some(shown) = guard.last_show_at {
                                    if shown.elapsed() < Duration::from_millis(SHOW_BLUR_GRACE_MS) {
                                        return;
                                    }
                                }
                                guard.last_blur_hide = Some(Instant::now());
                                drop(guard);
                                let _ = win_deferred.hide();
                            });
                        }

                        #[cfg(not(target_os = "windows"))]
                        {
                            let mut guard = state_for_blur.inner.0.lock().unwrap();
                            if !guard.settings.pinned {
                                guard.last_blur_hide = Some(Instant::now());
                                drop(guard);
                                let _ = win_clone.hide();
                            }
                        }
                    }
                    _ => {}
                });
            }

            // Build native system tray icon + localized context menu
            let menu = build_tray_menu(app, shared.effective_lang())?;

            // macOS uses monochrome template icon (auto-inverts for light/dark menu bar);
            // Windows & Linux use dark-backed colored icon so it stays visible on light taskbars.
            #[cfg(target_os = "macos")]
            let tray_bytes: &[u8] = include_bytes!("../icons/tray-icon.png");
            #[cfg(not(target_os = "macos"))]
            let tray_bytes: &[u8] = include_bytes!("../icons/32x32.png");

            let tray_image = Image::from_bytes(tray_bytes)
                .unwrap_or_else(|_| app.default_window_icon().unwrap().clone());

            let state_for_menu = shared.clone();
            let state_for_click = shared.clone();
            let builder = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip("AgyUsage · Official CLI")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "toggle" => toggle_popover(app, &state_for_menu, None),
                    "refresh" => {
                        let active = state_for_menu
                            .inner
                            .0
                            .lock()
                            .unwrap()
                            .settings
                            .active_provider
                            .clone();
                        trigger_refresh_provider(app.clone(), state_for_menu.clone(), &active, true);
                    }
                    "refresh_all" => {
                        trigger_refresh_all_detected(app.clone(), state_for_menu.clone(), true);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(move |tray, event| {
                    #[cfg(target_os = "windows")]
                    let expected_state = MouseButtonState::Down;
                    #[cfg(not(target_os = "windows"))]
                    let expected_state = MouseButtonState::Up;

                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state,
                        rect,
                        ..
                    } = event
                    {
                        if button_state == expected_state {
                            toggle_popover(tray.app_handle(), &state_for_click, Some(rect));
                        }
                    }
                });

            #[cfg(target_os = "macos")]
            let builder = builder.icon_templated(tray_image);
            #[cfg(not(target_os = "macos"))]
            let builder = builder.icon(tray_image);

            builder.build(app)?;
            update_tray_appearance(app.handle(), &shared);
            start_low_freq_scheduler(app.handle().clone(), shared.clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            get_local_token_usage,
            refresh_quota,
            refresh_all_quotas,
            set_active_provider,
            scan_token_usage,
            update_settings,
            open_github_repo,
            show_main_window,
            hide_window,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running AgyUsage");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pty_quota::{QuotaGroup, QuotaWindow};

    fn make_snap(provider: &str, group_name: &str, five_h: Option<f64>, weekly: Option<f64>) -> QuotaSnapshot {
        QuotaSnapshot {
            provider: provider.to_string(),
            source: format!("official-{provider}-cli"),
            agy_binary: format!("/bin/{provider}"),
            cli_version: Some("1.0.0".to_string()),
            account: None,
            plan: None,
            fetched_at: Utc::now().to_rfc3339(),
            cached: false,
            groups: vec![QuotaGroup {
                name: group_name.to_string(),
                models: vec![],
                weekly: weekly.map(|rem| QuotaWindow {
                    remaining_percent: rem,
                    used_percent: 100.0 - rem,
                    status_text: "Refreshes in 2d".to_string(),
                    resets_in: Some("2d".to_string()),
                }),
                five_hour: five_h.map(|rem| QuotaWindow {
                    remaining_percent: rem,
                    used_percent: 100.0 - rem,
                    status_text: "Refreshes in 2h".to_string(),
                    resets_in: Some("2h".to_string()),
                }),
            }],
        }
    }

    #[test]
    fn tray_summary_includes_weekly_only_groups() {
        let snap = make_snap(PROVIDER_ANTIGRAVITY, "GEMINI MODELS", None, Some(88.0));
        let (title, tooltip) = format_tray_summary(&snap);
        assert_eq!(title.as_deref(), Some(" 88%"));
        assert!(tooltip.contains("Gemini 7d:88%"));
    }

    #[test]
    fn tray_summary_handles_codex_and_claude_multi_provider() {
        let codex_snap = make_snap(PROVIDER_CODEX, "CODEX", None, Some(72.0));
        let (codex_title, codex_tip) = format_tray_summary(&codex_snap);
        assert_eq!(codex_title.as_deref(), Some(" 72%"));
        assert!(codex_tip.contains("Codex 7d:72%"));

        let claude_snap = make_snap(PROVIDER_CLAUDE, "CLAUDE MODELS", Some(91.0), Some(84.0));
        let (claude_title, claude_tip) = format_tray_summary(&claude_snap);
        assert_eq!(claude_title.as_deref(), Some(" 91%"));
        assert!(claude_tip.contains("Claude 5h:91% 7d:84%"));

        let mut snaps = BTreeMap::new();
        snaps.insert(PROVIDER_ANTIGRAVITY.to_string(), None);
        snaps.insert(PROVIDER_CODEX.to_string(), Some(codex_snap));
        snaps.insert(PROVIDER_CLAUDE.to_string(), Some(claude_snap));

        let (multi_title, multi_tip) = format_multi_provider_tray(PROVIDER_CLAUDE, &snaps);
        assert_eq!(multi_title.as_deref(), Some(" 91%"));
        let tip = multi_tip.unwrap();
        assert!(tip.contains("Claude 5h:91% 7d:84%"));
        assert!(tip.contains("Codex 7d:72%"));
    }

    #[test]
    fn smart_startup_provider_selection() {
        assert_eq!(
            choose_default_provider(false, "antigravity", true, true, true),
            PROVIDER_ANTIGRAVITY
        );
        assert_eq!(
            choose_default_provider(false, "antigravity", false, true, true),
            PROVIDER_CODEX
        );
        assert_eq!(
            choose_default_provider(false, "antigravity", false, false, true),
            PROVIDER_CLAUDE
        );
        assert_eq!(
            choose_default_provider(false, "antigravity", false, false, false),
            PROVIDER_ANTIGRAVITY
        );
        // Existing settings always respected even if CLI isn't detected
        assert_eq!(
            choose_default_provider(true, "claude", true, true, false),
            PROVIDER_CLAUDE
        );
    }

    #[test]
    fn scheduler_anchor_persists_across_wakeups_when_no_cache_exists() {
        let mut last_auto_sweep_utc: Option<DateTime<Utc>> = None;
        let mut providers: BTreeMap<String, ProviderRuntimeState> = BTreeMap::new();
        providers.insert(
            PROVIDER_ANTIGRAVITY.to_string(),
            ProviderRuntimeState::default(),
        );

        let t0 = DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let anchor0 = resolve_scheduler_anchor(&mut last_auto_sweep_utc, &providers, t0);
        assert_eq!(anchor0, t0);
        assert_eq!(last_auto_sweep_utc, Some(t0));

        // Simulate 60s wakeup slice: anchor MUST remain at t0 so elapsed time advances.
        let t1 = t0 + chrono::Duration::seconds(60);
        let anchor1 = resolve_scheduler_anchor(&mut last_auto_sweep_utc, &providers, t1);
        assert_eq!(anchor1, t0);
        assert_eq!((t1 - anchor1).num_seconds(), 60);

        // Simulate reaching 15-minute target (900s).
        let t_due = t0 + chrono::Duration::seconds(900);
        let anchor_due = resolve_scheduler_anchor(&mut last_auto_sweep_utc, &providers, t_due);
        assert_eq!(anchor_due, t0);
        assert_eq!((t_due - anchor_due).num_seconds(), 900);

        // A newer manual provider attempt advances the effective anchor cleanly.
        let t_manual = t0 + chrono::Duration::seconds(300);
        providers.get_mut(PROVIDER_ANTIGRAVITY).unwrap().last_attempt_utc = Some(t_manual);
        let anchor_after_manual =
            resolve_scheduler_anchor(&mut last_auto_sweep_utc, &providers, t_due);
        assert_eq!(anchor_after_manual, t_manual);
    }

    #[test]
    fn tray_provider_resolution_follows_active_or_explicit() {
        let mut s = AppSettings {
            active_provider: PROVIDER_CODEX.to_string(),
            tray_provider: "active".to_string(),
            ..AppSettings::default()
        };
        assert_eq!(resolve_tray_provider(&s), PROVIDER_CODEX);

        s.tray_provider = PROVIDER_CLAUDE.to_string();
        assert_eq!(resolve_tray_provider(&s), PROVIDER_CLAUDE);
    }

    #[test]
    fn resolves_language_from_preference_and_system_locale() {
        assert_eq!(resolve_language("auto", "zh-Hans-CN"), "zh");
        assert_eq!(resolve_language("auto", "zh_CN"), "zh");
        assert_eq!(resolve_language("auto", "en-US"), "en");
        assert_eq!(resolve_language("auto", "ja-JP"), "en");
        assert_eq!(resolve_language("en", "zh-CN"), "en");
        assert_eq!(resolve_language("zh", "en-US"), "zh");
    }
}
