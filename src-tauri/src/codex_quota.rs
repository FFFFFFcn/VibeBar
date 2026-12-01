use crate::pty_quota::{QuotaGroup, QuotaSnapshot, QuotaWindow};
use chrono::{DateTime, Local, NaiveDate, Utc};
use serde_json::Value;
use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const STDERR_CAP_BYTES: usize = 16 * 1024;
const STDERR_COLLECT_TIMEOUT: Duration = Duration::from_millis(150);
const DEFAULT_MODEL_NAME: &str = "codex";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Normalized local token usage record produced by offline session scanning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderTokenRecord {
    pub local_date: NaiveDate,
    pub model: String,
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub total_tokens: u64,
    pub turns: u64,
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|m| (m.permissions().mode() & 0o111) != 0)
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref(),
            Some("exe" | "cmd" | "bat" | "com")
        )
    }
}

fn search_in_path(binary_names: &[&str]) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        for name in binary_names {
            let candidate = dir.join(name);
            if is_executable_file(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn expand_tilde(raw: &str) -> PathBuf {
    let rest = raw
        .strip_prefix("~/")
        .or_else(|| raw.strip_prefix("~\\"));
    if let Some(sub) = rest {
        if let Some(home) = dirs::home_dir() {
            return home.join(sub);
        }
    }
    PathBuf::from(raw)
}

#[cfg(not(windows))]
fn nvm_node_bin_dirs(home: &Path) -> Vec<PathBuf> {
    let versions_dir = home.join(".nvm").join("versions").join("node");
    let Ok(entries) = fs::read_dir(&versions_dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<(Vec<u64>, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let bin_dir = entry.path().join("bin");
        if !bin_dir.is_dir() {
            continue;
        }
        let ver_parts: Vec<u64> = name
            .trim_start_matches('v')
            .split('.')
            .filter_map(|part| part.parse::<u64>().ok())
            .collect();
        dirs.push((ver_parts, name, bin_dir));
    }
    // Prefer newest Node version first.
    dirs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    dirs.into_iter().map(|(_, _, p)| p).collect()
}

/// Locate the unmodified official `codex` CLI binary across macOS, Linux, and Windows.
pub fn find_codex_binary(custom_path: Option<&str>) -> Result<PathBuf, String> {
    if let Some(explicit) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let expanded = expand_tilde(explicit);
        if is_executable_file(&expanded) {
            return Ok(expanded);
        }
        return Err(format!(
            "Custom `codex` path is not executable: {}",
            expanded.display()
        ));
    }

    #[cfg(windows)]
    let names = &["codex.exe", "codex.cmd", "codex.bat"];
    #[cfg(not(windows))]
    let names = &["codex"];

    if let Some(found) = search_in_path(names) {
        return Ok(found);
    }

    let mut fallbacks: Vec<PathBuf> = Vec::new();

    #[cfg(not(windows))]
    {
        fallbacks.push(PathBuf::from("/opt/homebrew/bin/codex"));
        fallbacks.push(PathBuf::from("/usr/local/bin/codex"));
        if let Some(home) = dirs::home_dir() {
            fallbacks.push(home.join(".local").join("bin").join("codex"));
            fallbacks.push(home.join(".npm-global").join("bin").join("codex"));
            fallbacks.push(home.join(".volta").join("bin").join("codex"));
            fallbacks.push(home.join(".bun").join("bin").join("codex"));
            fallbacks.push(home.join(".cargo").join("bin").join("codex"));
            for nvm_bin in nvm_node_bin_dirs(&home) {
                fallbacks.push(nvm_bin.join("codex"));
            }
        }
    }

    #[cfg(windows)]
    {
        if let Ok(app_data) = env::var("APPDATA") {
            let npm = PathBuf::from(&app_data).join("npm");
            fallbacks.push(npm.join("codex.cmd"));
            fallbacks.push(npm.join("codex.exe"));
            fallbacks.push(npm.join("codex.bat"));
        }
        if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
            let base = PathBuf::from(&local_app_data);
            fallbacks.push(base.join("Programs").join("codex").join("codex.exe"));
            fallbacks.push(base.join("Codex").join("codex.exe"));
            fallbacks.push(base.join("pnpm").join("codex.cmd"));
            fallbacks.push(base.join("Volta").join("bin").join("codex.exe"));
        }
        if let Some(home) = dirs::home_dir() {
            fallbacks.push(home.join(".local").join("bin").join("codex.exe"));
            fallbacks.push(home.join(".local").join("bin").join("codex.cmd"));
            fallbacks.push(home.join(".npm-global").join("codex.cmd"));
            fallbacks.push(home.join(".volta").join("bin").join("codex.exe"));
            fallbacks.push(home.join(".bun").join("bin").join("codex.exe"));
        }
    }

    for candidate in fallbacks {
        if is_executable_file(&candidate) {
            return Ok(candidate);
        }
    }

    Err(
        "Official `codex` CLI not found. Install Codex CLI or set the binary path in Settings."
            .to_string(),
    )
}

/// Build an augmented `PATH` so `#!/usr/bin/env node` inside `codex.js` reliably
/// resolves `node` even when launched from a minimal GUI environment (e.g. macOS Finder).
fn augmented_path_env(codex_path: &Path) -> String {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut push_unique = |dir: PathBuf| {
        if !dir.as_os_str().is_empty() && !paths.contains(&dir) {
            paths.push(dir);
        }
    };

    if let Some(parent) = codex_path.parent() {
        push_unique(parent.to_path_buf());
    }
    if let Ok(canon) = fs::canonicalize(codex_path) {
        if let Some(parent) = canon.parent() {
            push_unique(parent.to_path_buf());
        }
    }

    if let Some(existing) = env::var_os("PATH") {
        for dir in env::split_paths(&existing) {
            push_unique(dir);
        }
    }

    #[cfg(not(windows))]
    {
        for extra in ["/opt/homebrew/bin", "/usr/local/bin"] {
            push_unique(PathBuf::from(extra));
        }
        if let Some(home) = dirs::home_dir() {
            for rel in [
                ".volta/bin",
                ".bun/bin",
                ".npm-global/bin",
                ".local/bin",
                ".fnm/current/bin",
                ".asdf/shims",
                ".mise/shims",
            ] {
                let candidate = home.join(rel);
                if candidate.is_dir() {
                    push_unique(candidate);
                }
            }
            for nvm_bin in nvm_node_bin_dirs(&home) {
                push_unique(nvm_bin);
            }
        }
        for extra in ["/usr/bin", "/bin"] {
            push_unique(PathBuf::from(extra));
        }
    }

    #[cfg(windows)]
    {
        if let Ok(pf) = env::var("ProgramFiles") {
            push_unique(PathBuf::from(pf).join("nodejs"));
        }
        if let Ok(app_data) = env::var("APPDATA") {
            push_unique(PathBuf::from(app_data).join("npm"));
        }
        if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
            let base = PathBuf::from(local_app_data);
            push_unique(base.join("Programs").join("nodejs"));
            push_unique(base.join("Volta").join("bin"));
        }
        if let Some(home) = dirs::home_dir() {
            push_unique(home.join(".volta").join("bin"));
            push_unique(home.join(".bun").join("bin"));
        }
    }

    env::join_paths(paths)
        .map(|os| os.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// RAII child guard ensuring the spawned `codex app-server` (and any child process tree)
/// is terminated and reaped on timeout, error, or early drop.
struct ChildGuard {
    child: Child,
    #[cfg_attr(not(any(unix, windows)), allow(dead_code))]
    pid: u32,
}

impl ChildGuard {
    fn new(child: Child) -> Self {
        let pid = child.id();
        Self { child, pid }
    }

    fn shutdown(mut self, stdin: Option<ChildStdin>) {
        // Close stdin first to signal clean EOF to `codex app-server --stdio`.
        drop(stdin);

        let grace_deadline = Instant::now() + Duration::from_millis(300);
        while Instant::now() < grace_deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }

        self.force_kill();
    }

    fn force_kill(&mut self) {
        #[cfg(windows)]
        if self.pid > 0 {
            use std::os::windows::process::CommandExt;
            // Terminate the entire process tree (e.g. `cmd.exe /C codex.cmd` -> `node.exe` -> `codex.exe`).
            let _ = Command::new("taskkill")
                .args(["/PID", &self.pid.to_string(), "/T", "/F"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        let _ = self.child.kill();
        #[cfg(unix)]
        if self.pid > 1 {
            // Spawned with `process_group(0)` so signaling `-pid` also cleans up
            // any grandchild spawned by a `#!/usr/bin/env node` wrapper script.
            unsafe {
                libc::kill(-(self.pid as i32), libc::SIGKILL);
            }
        }
        let _ = self.child.wait();
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.force_kill();
        }
    }
}

fn build_codex_command(codex_path: &Path, sandbox_dir: &Path) -> Command {
    const ARGS: &[&str] = &["app-server", "--stdio"];

    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;

        let is_batch = matches!(
            codex_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref(),
            Some("cmd" | "bat")
        );
        let mut c = if is_batch {
            let comspec = env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into());
            let mut inner = Command::new(comspec);
            let raw_cmd = crate::pty_quota::format_windows_cmd_c_raw_arg(
                &codex_path.to_string_lossy(),
                ARGS,
            );
            inner.args(["/D", "/S", "/C"]).raw_arg(raw_cmd);
            inner
        } else {
            let mut inner = Command::new(codex_path);
            inner.args(ARGS);
            inner
        };
        c.creation_flags(CREATE_NO_WINDOW);
        c
    };

    #[cfg(not(windows))]
    let mut cmd = {
        use std::os::unix::process::CommandExt;
        let mut c = Command::new(codex_path);
        c.process_group(0);
        c.args(ARGS);
        c
    };

    cmd.current_dir(sandbox_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let path_env = augmented_path_env(codex_path);
    if !path_env.is_empty() {
        cmd.env("PATH", path_env);
    }

    cmd
}

/// Extract CLI version from `initialize.result.userAgent`, e.g.
/// `"agy-usage/0.172.0 (Mac OS 26.6.2; arm64) ..."` -> `Some("0.172.0")`.
fn parse_cli_version(user_agent: &str) -> Option<String> {
    let first_token = user_agent.split_whitespace().next()?;
    let (_, ver) = first_token.split_once('/')?;
    let trimmed = ver.trim();
    if trimmed.is_empty() || !trimmed.chars().next()?.is_ascii_digit() {
        return None;
    }
    Some(trimmed.to_string())
}

fn format_plan_type(account_type: Option<&str>, plan_type: Option<&str>) -> Option<String> {
    if account_type.is_some_and(|t| t.eq_ignore_ascii_case("apikey")) {
        return Some("API Key".to_string());
    }
    let raw = plan_type.map(str::trim).filter(|s| !s.is_empty())?;
    let formatted = match raw.to_ascii_lowercase().as_str() {
        "pro" => "Pro".to_string(),
        "plus" => "Plus".to_string(),
        "team" => "Team".to_string(),
        "enterprise" => "Enterprise".to_string(),
        "business" => "Business".to_string(),
        "edu" => "Edu".to_string(),
        "free" => "Free".to_string(),
        "go" => "Go".to_string(),
        "apikey" | "api_key" | "api-key" => "API Key".to_string(),
        _ => {
            let mut chars = raw.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => return None,
            }
        }
    };
    Some(formatted)
}

/// Format Unix timestamp `resets_at` relative to `now_utc`, e.g. `"3d 4h"`, `"2h 15m"`, `"12m"`, `"< 1m"`.
fn format_resets_in(resets_at_unix: i64, now_utc: DateTime<Utc>) -> String {
    let diff_secs = resets_at_unix - now_utc.timestamp();
    if diff_secs < 60 {
        return "< 1m".to_string();
    }
    let total_mins = diff_secs / 60;
    let days = total_mins / (24 * 60);
    let hours = (total_mins % (24 * 60)) / 60;
    let mins = total_mins % 60;

    if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        if mins > 0 {
            format!("{hours}h {mins}m")
        } else {
            format!("{hours}h")
        }
    } else {
        format!("{mins}m")
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn format_credits_note(credits: Option<&Value>) -> Option<String> {
    let obj = credits.filter(|v| v.is_object())?;
    if obj.get("unlimited").and_then(Value::as_bool) == Some(true) {
        return Some("Unlimited credits".to_string());
    }
    if obj.get("hasCredits").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let balance = obj.get("balance").and_then(|v| {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
    });
    match balance {
        Some(b) if b.is_finite() && b > 0.0 => Some(format!("Credits: {:.2}", b)),
        _ => None,
    }
}

fn parse_rate_limit_window(
    window: &Value,
    credits_note: Option<&str>,
    now_utc: DateTime<Utc>,
) -> Option<(QuotaWindow, Option<u64>)> {
    let used_raw = window
        .get("usedPercent")
        .or_else(|| window.get("used_percent"))
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())?;
    let used_percent = round2(used_raw.clamp(0.0, 100.0));
    let remaining_percent = round2((100.0 - used_percent).clamp(0.0, 100.0));

    let window_mins = window
        .get("windowDurationMins")
        .or_else(|| window.get("window_minutes"))
        .and_then(Value::as_u64);

    let resets_in = window
        .get("resetsAt")
        .or_else(|| window.get("resets_at"))
        .and_then(Value::as_i64)
        .filter(|&ts| ts > 0)
        .map(|ts| format_resets_in(ts, now_utc));

    let status_text = match (resets_in.as_deref(), credits_note) {
        (Some(r), Some(c)) => format!("Resets in {r} · {c}"),
        (Some(r), None) => format!("Resets in {r}"),
        (None, Some(c)) => c.to_string(),
        (None, None) => String::new(),
    };

    Some((
        QuotaWindow {
            remaining_percent,
            used_percent,
            status_text,
            resets_in,
        },
        window_mins,
    ))
}

fn is_five_hour_slot(window_mins: Option<u64>) -> bool {
    window_mins.map(|m| m <= 360).unwrap_or(true)
}

fn format_group_name(limit_id: &str, limit_name: Option<&str>) -> String {
    if let Some(name) = limit_name.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_string();
    }
    if limit_id.eq_ignore_ascii_case("codex") {
        return "CODEX MODELS".to_string();
    }
    let cleaned = limit_id.replace(['_', '-'], " ").trim().to_string();
    if cleaned.is_empty() {
        "CODEX MODELS".to_string()
    } else {
        cleaned.to_uppercase()
    }
}

fn parse_limit_entry(limit_id: &str, entry: &Value, now_utc: DateTime<Utc>) -> Option<QuotaGroup> {
    let credits_note = format_credits_note(entry.get("credits"));
    let primary = entry
        .get("primary")
        .filter(|v| v.is_object())
        .and_then(|w| parse_rate_limit_window(w, credits_note.as_deref(), now_utc));
    let secondary = entry
        .get("secondary")
        .filter(|v| v.is_object())
        .and_then(|w| parse_rate_limit_window(w, credits_note.as_deref(), now_utc));

    let (five_hour, weekly) = match (primary, secondary) {
        (Some((pw, pm)), Some((sw, sm))) => {
            let p_5h = is_five_hour_slot(pm);
            let s_5h = is_five_hour_slot(sm);
            if p_5h && !s_5h {
                (Some(pw), Some(sw))
            } else if !p_5h && s_5h {
                (Some(sw), Some(pw))
            } else {
                // Both windows mapped to the same slot: place primary in five_hour and secondary in weekly.
                (Some(pw), Some(sw))
            }
        }
        (Some((pw, pm)), None) => {
            if is_five_hour_slot(pm) {
                (Some(pw), None)
            } else {
                (None, Some(pw))
            }
        }
        (None, Some((sw, sm))) => {
            if is_five_hour_slot(sm) {
                (Some(sw), None)
            } else {
                (None, Some(sw))
            }
        }
        (None, None) => return None,
    };

    let limit_name = entry
        .get("limitName")
        .or_else(|| entry.get("limit_name"))
        .and_then(Value::as_str);
    let name = format_group_name(limit_id, limit_name);

    let mut models: Vec<String> = Vec::new();
    if let Some(slug) = entry
        .get("normalModelSlug")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        models.push(slug.to_string());
    } else if let Some(ln) = limit_name.map(str::trim).filter(|s| !s.is_empty()) {
        models.push(ln.to_string());
    }

    Some(QuotaGroup {
        name,
        models,
        weekly,
        five_hour,
    })
}

fn rpc_error_message(resp: &Value) -> Option<String> {
    let err = resp.get("error").filter(|v| !v.is_null())?;
    let msg = err
        .get("message")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| err.to_string());
    Some(msg)
}

fn looks_like_auth_error(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.contains("not logged in")
        || lower.contains("unauthenticated")
        || lower.contains("unauthorized")
        || lower.contains("login required")
        || lower.contains("authentication required")
}

fn parse_rpc_responses(
    init_resp: Option<&Value>,
    account_resp: &Value,
    limits_resp: &Value,
    codex_binary: &str,
    now_utc: DateTime<Utc>,
) -> Result<QuotaSnapshot, String> {
    let cli_version = init_resp
        .and_then(|v| v.get("result"))
        .and_then(|r| r.get("userAgent"))
        .and_then(Value::as_str)
        .and_then(parse_cli_version);

    if let Some(err_msg) = rpc_error_message(account_resp) {
        if looks_like_auth_error(&err_msg) {
            return Err("Not logged in to Codex CLI. Run `codex login`.".to_string());
        }
        return Err(format!("Codex account/read failed: {err_msg}"));
    }

    let acct_result = account_resp.get("result").unwrap_or(&Value::Null);
    let requires_auth = acct_result
        .get("requiresOpenaiAuth")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let account_obj = acct_result.get("account").filter(|v| v.is_object());

    if requires_auth && account_obj.is_none() {
        return Err("Not logged in to Codex CLI. Run `codex login`.".to_string());
    }

    let account_type = account_obj
        .and_then(|a| a.get("type"))
        .and_then(Value::as_str);
    let is_api_key = account_type.is_some_and(|t| t.eq_ignore_ascii_case("apikey"));

    let email = account_obj
        .and_then(|a| a.get("email"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    let account_plan_raw = account_obj
        .and_then(|a| a.get("planType"))
        .and_then(Value::as_str);

    // Handle `account/rateLimits/read` errors cleanly (tolerate in API Key mode).
    if let Some(err_msg) = rpc_error_message(limits_resp) {
        if is_api_key {
            return Ok(QuotaSnapshot {
                provider: "codex".to_string(),
                source: "official-codex-app-server".to_string(),
                agy_binary: codex_binary.to_string(),
                cli_version,
                account: email,
                plan: Some("API Key".to_string()),
                fetched_at: now_utc.to_rfc3339(),
                cached: false,
                groups: Vec::new(),
            });
        }
        if looks_like_auth_error(&err_msg) {
            return Err("Not logged in to Codex CLI. Run `codex login`.".to_string());
        }
        return Err(format!("Codex rateLimits/read failed: {err_msg}"));
    }

    let limits_result = limits_resp.get("result").unwrap_or(&Value::Null);
    let mut entries: Vec<(String, &Value)> = Vec::new();

    if let Some(by_id) = limits_result
        .get("rateLimitsByLimitId")
        .and_then(Value::as_object)
    {
        for (id, val) in by_id {
            if val.is_object() {
                entries.push((id.clone(), val));
            }
        }
        entries.sort_by(|a, b| {
            let a_is_codex = a.0.eq_ignore_ascii_case("codex");
            let b_is_codex = b.0.eq_ignore_ascii_case("codex");
            b_is_codex.cmp(&a_is_codex).then_with(|| a.0.cmp(&b.0))
        });
    }
    if entries.is_empty() {
        if let Some(single) = limits_result.get("rateLimits").filter(|v| v.is_object()) {
            let id = single
                .get("limitId")
                .or_else(|| single.get("limit_id"))
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("codex")
                .to_string();
            entries.push((id, single));
        }
    }

    let limits_plan_raw = limits_result
        .get("rateLimits")
        .and_then(|r| r.get("planType"))
        .and_then(Value::as_str)
        .or_else(|| {
            entries
                .first()
                .and_then(|(_, v)| v.get("planType"))
                .and_then(Value::as_str)
        });

    let plan = format_plan_type(account_type, account_plan_raw.or(limits_plan_raw));

    let mut groups: Vec<QuotaGroup> = Vec::with_capacity(entries.len());
    for (limit_id, entry) in &entries {
        if let Some(group) = parse_limit_entry(limit_id, entry, now_utc) {
            groups.push(group);
        }
    }

    if groups.is_empty() && !is_api_key {
        if account_obj.is_none() {
            return Err("Not logged in to Codex CLI. Run `codex login`.".to_string());
        }
        return Err("Codex CLI returned no rate limit windows.".to_string());
    }

    Ok(QuotaSnapshot {
        provider: "codex".to_string(),
        source: "official-codex-app-server".to_string(),
        agy_binary: codex_binary.to_string(),
        cli_version,
        account: email,
        plan,
        fetched_at: now_utc.to_rfc3339(),
        cached: false,
        groups,
    })
}

fn spawn_stderr_collector<R: Read + Send + 'static>(mut err_pipe: R) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = err_pipe
            .by_ref()
            .take(STDERR_CAP_BYTES as u64)
            .read_to_end(&mut buf);
        // Drain any remainder without buffering.
        let mut discard = [0u8; 1024];
        while let Ok(n) = err_pipe.read(&mut discard) {
            if n == 0 {
                break;
            }
        }
        let _ = tx.send(String::from_utf8_lossy(&buf).trim().to_string());
    });
    rx
}

fn collect_stderr_snippet(
    rx: Option<mpsc::Receiver<String>>,
    wait_limit: Duration,
) -> Option<String> {
    let text = rx?.recv_timeout(wait_limit).ok()?;
    let first_line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    Some(first_line.chars().take(240).collect())
}

/// Launch the unmodified official `codex` binary in JSON-RPC stdio mode (`codex app-server --stdio`),
/// query `account/read` and `account/rateLimits/read`, and shut down cleanly without any PTY or HTTP.
pub fn fetch_live_quota(
    custom_path: Option<&str>,
    timeout: Duration,
) -> Result<QuotaSnapshot, String> {
    let codex_path = find_codex_binary(custom_path)?;
    let codex_display = codex_path.to_string_lossy().into_owned();
    let sandbox_dir = dirs::config_dir()
        .unwrap_or_else(env::temp_dir)
        .join("vibebar")
        .join("pty-sandbox");
    let _ = fs::create_dir_all(&sandbox_dir);

    let mut cmd = build_codex_command(&codex_path, &sandbox_dir);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch official `codex` CLI: {e}"))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open stdin for `codex app-server`.".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to open stdout for `codex app-server`.".to_string())?;
    let stderr = child.stderr.take();

    let child_guard = ChildGuard::new(child);

    // Drain stderr concurrently (capped) via bounded channel so a lingering grandchild
    // holding stderr can never block cleanup or hang the refresh worker.
    let stderr_rx = stderr.map(spawn_stderr_collector);

    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            match line {
                Ok(text) => {
                    if tx.send(text).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    const RPC_LINES: &[&str] = &[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"vibebar","version":"0.2.0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"account/read","params":{"refreshToken":false}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"account/rateLimits/read","params":null}"#,
    ];

    for line in RPC_LINES {
        if let Err(e) = writeln!(stdin, "{line}") {
            child_guard.shutdown(Some(stdin));
            let stderr_note = collect_stderr_snippet(stderr_rx, STDERR_COLLECT_TIMEOUT);
            return Err(match stderr_note {
                Some(note) => format!("Codex CLI exited before accepting JSON-RPC request: {note}"),
                None => format!("Failed writing JSON-RPC request to `codex`: {e}"),
            });
        }
    }
    if let Err(e) = stdin.flush() {
        child_guard.shutdown(Some(stdin));
        let stderr_note = collect_stderr_snippet(stderr_rx, STDERR_COLLECT_TIMEOUT);
        return Err(match stderr_note {
            Some(note) => format!("Codex CLI exited before accepting JSON-RPC request: {note}"),
            None => format!("Failed flushing JSON-RPC request to `codex`: {e}"),
        });
    }

    let deadline = Instant::now() + timeout;
    let mut init_resp: Option<Value> = None;
    let mut account_resp: Option<Value> = None;
    let mut limits_resp: Option<Value> = None;
    let mut disconnected = false;

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining.min(Duration::from_millis(100))) {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
                    continue;
                };
                // Ignore server-initiated requests/notifications (which carry a `method` field).
                if val.get("method").is_some() {
                    continue;
                }
                match val.get("id").and_then(Value::as_u64) {
                    Some(1) => init_resp = Some(val),
                    Some(2) => account_resp = Some(val),
                    Some(3) => limits_resp = Some(val),
                    _ => {}
                }
                if account_resp.is_some() && limits_resp.is_some() {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                disconnected = true;
                break;
            }
        }
    }

    child_guard.shutdown(Some(stdin));

    let (Some(acct), Some(limits)) = (account_resp, limits_resp) else {
        if disconnected {
            let stderr_note = collect_stderr_snippet(stderr_rx, STDERR_COLLECT_TIMEOUT);
            return Err(match stderr_note {
                Some(note) => format!("Codex CLI exited before returning quota data: {note}"),
                None => "Codex CLI exited before returning quota data.".to_string(),
            });
        }
        return Err(format!(
            "Timed out waiting for Codex CLI quota response ({}s).",
            timeout.as_secs()
        ));
    };

    parse_rpc_responses(init_resp.as_ref(), &acct, &limits, &codex_display, Utc::now())
}

fn val_u64(obj: &Value, key: &str) -> u64 {
    obj.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn parse_rfc3339_local_date(ts: &str) -> Option<NaiveDate> {
    DateTime::parse_from_rfc3339(ts)
        .ok()
        .map(|dt| dt.with_timezone(&Local).date_naive())
}

fn file_recently_modified(path: &Path, cutoff: SystemTime) -> bool {
    path.metadata()
        .and_then(|m| m.modified())
        .map(|mtime| mtime >= cutoff)
        .unwrap_or(false)
}

fn normalize_usage(usage: &Value) -> Option<(u64, u64, u64, u64, u64)> {
    let raw_input = val_u64(usage, "input_tokens");
    let cached_input = val_u64(usage, "cached_input_tokens");
    let cache_write = val_u64(usage, "cache_write_input_tokens");
    let output_tokens = val_u64(usage, "output_tokens");
    let reasoning_tokens = val_u64(usage, "reasoning_output_tokens");
    let reported_total = val_u64(usage, "total_tokens");

    // In Codex JSONL, `input_tokens` includes `cached_input_tokens`
    // (`input_tokens + output_tokens == total_tokens`).
    let base_uncached = raw_input.saturating_sub(cached_input);
    let uncached_input = if cache_write > 0
        && reported_total > 0
        && raw_input.saturating_add(output_tokens) < reported_total
        && raw_input
            .saturating_add(cache_write)
            .saturating_add(output_tokens)
            == reported_total
    {
        base_uncached.saturating_add(cache_write)
    } else {
        base_uncached
    };

    let computed_total = uncached_input
        .saturating_add(cached_input)
        .saturating_add(output_tokens);
    let total_tokens = if reported_total > 0 {
        reported_total
    } else {
        computed_total
    };

    if total_tokens == 0 {
        return None;
    }

    Some((
        uncached_input,
        cached_input,
        output_tokens,
        reasoning_tokens,
        total_tokens,
    ))
}

fn usage_snapshot_tuple(usage: &Value) -> (u64, u64, u64, u64, u64, u64) {
    (
        val_u64(usage, "input_tokens"),
        val_u64(usage, "cached_input_tokens"),
        val_u64(usage, "cache_write_input_tokens"),
        val_u64(usage, "output_tokens"),
        val_u64(usage, "reasoning_output_tokens"),
        val_u64(usage, "total_tokens"),
    )
}

fn parse_session_reader<R: BufRead>(
    mut reader: R,
    cutoff_date: NaiveDate,
) -> Vec<ProviderTokenRecord> {
    let mut current_model = DEFAULT_MODEL_NAME.to_string();
    let mut seen_response_ids: HashSet<String> = HashSet::new();
    let mut has_any_token_usage_record = false;
    let mut tur_records: Vec<ProviderTokenRecord> = Vec::new();

    let mut last_total_snapshot: Option<(u64, u64, u64, u64, u64, u64)> = None;
    let mut tc_records: Vec<ProviderTokenRecord> = Vec::new();
    let mut raw_line = Vec::new();

    loop {
        raw_line.clear();
        match reader.read_until(b'\n', &mut raw_line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        let Ok(line) = std::str::from_utf8(&raw_line) else {
            continue;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Fast substring pre-filter avoids JSON parsing huge tool outputs and message payloads.
        if !trimmed.contains("turn_context")
            && !trimmed.contains("token_usage_record")
            && !trimmed.contains("token_count")
        {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let Some(event_type) = val.get("type").and_then(Value::as_str) else {
            continue;
        };

        match event_type {
            "turn_context" => {
                if let Some(m) = val
                    .get("payload")
                    .and_then(|p| p.get("model"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    current_model = m.to_string();
                }
            }
            "token_usage_record" => {
                has_any_token_usage_record = true;
                let Some(payload) = val.get("payload").filter(|v| v.is_object()) else {
                    continue;
                };
                if let Some(resp_id) = payload
                    .get("response_id")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if !seen_response_ids.insert(resp_id.to_string()) {
                        continue;
                    }
                }
                let Some(ts) = val.get("timestamp").and_then(Value::as_str) else {
                    continue;
                };
                let Some(local_date) = parse_rfc3339_local_date(ts) else {
                    continue;
                };
                if local_date < cutoff_date {
                    continue;
                }
                let Some(usage) = payload.get("usage").filter(|v| v.is_object()) else {
                    continue;
                };
                let Some((input_tokens, cached_input_tokens, output_tokens, reasoning_tokens, total_tokens)) =
                    normalize_usage(usage)
                else {
                    continue;
                };

                tur_records.push(ProviderTokenRecord {
                    local_date,
                    model: current_model.clone(),
                    input_tokens,
                    cached_input_tokens,
                    output_tokens,
                    reasoning_tokens,
                    total_tokens,
                    turns: 1,
                });
            }
            "event_msg" => {
                if has_any_token_usage_record {
                    continue;
                }
                let Some(payload) = val.get("payload").filter(|v| v.is_object()) else {
                    continue;
                };
                if payload.get("type").and_then(Value::as_str) != Some("token_count") {
                    continue;
                }
                let Some(info) = payload.get("info").filter(|v| v.is_object()) else {
                    continue;
                };

                if let Some(total_usage) = info.get("total_token_usage").filter(|v| v.is_object()) {
                    let snap = usage_snapshot_tuple(total_usage);
                    if last_total_snapshot == Some(snap) {
                        continue;
                    }
                    last_total_snapshot = Some(snap);
                }

                let Some(ts) = val.get("timestamp").and_then(Value::as_str) else {
                    continue;
                };
                let Some(local_date) = parse_rfc3339_local_date(ts) else {
                    continue;
                };
                if local_date < cutoff_date {
                    continue;
                }
                let Some(last_usage) = info.get("last_token_usage").filter(|v| v.is_object())
                else {
                    continue;
                };
                let Some((input_tokens, cached_input_tokens, output_tokens, reasoning_tokens, total_tokens)) =
                    normalize_usage(last_usage)
                else {
                    continue;
                };

                tc_records.push(ProviderTokenRecord {
                    local_date,
                    model: current_model.clone(),
                    input_tokens,
                    cached_input_tokens,
                    output_tokens,
                    reasoning_tokens,
                    total_tokens,
                    turns: 1,
                });
            }
            _ => {}
        }
    }

    if has_any_token_usage_record {
        tur_records
    } else {
        tc_records
    }
}

fn collect_jsonl_files(dir: &Path, max_depth: usize, cutoff_mtime: SystemTime, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            if max_depth > 0 {
                collect_jsonl_files(&path, max_depth - 1, cutoff_mtime, out);
            }
        } else if file_type.is_file() {
            let is_jsonl = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"));
            if is_jsonl && file_recently_modified(&path, cutoff_mtime) {
                out.push(path);
            }
        }
    }
}

fn scan_codex_dir(
    codex_dir: &Path,
    cutoff_date: NaiveDate,
    cutoff_mtime: SystemTime,
) -> (u64, Vec<ProviderTokenRecord>) {
    let mut files: Vec<PathBuf> = Vec::new();

    let sessions_dir = codex_dir.join("sessions");
    if sessions_dir.is_dir() {
        collect_jsonl_files(&sessions_dir, 4, cutoff_mtime, &mut files);
    }

    let archived_dir = codex_dir.join("archived_sessions");
    if archived_dir.is_dir() {
        collect_jsonl_files(&archived_dir, 4, cutoff_mtime, &mut files);
    }

    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    files.retain(|p| {
        let key = fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        seen_paths.insert(key)
    });

    let mut sessions_counted: u64 = 0;
    let mut all_records: Vec<ProviderTokenRecord> = Vec::new();

    for path in files {
        let Ok(file) = File::open(&path) else {
            continue;
        };
        let records = parse_session_reader(BufReader::new(file), cutoff_date);
        if !records.is_empty() {
            sessions_counted += 1;
            all_records.extend(records);
        }
    }

    (sessions_counted, all_records)
}

/// Pure offline, read-only scan of local Codex CLI session logs under `~/.codex/sessions/`
/// and `~/.codex/archived_sessions/`. Zero network, zero credentials.
pub fn scan_local_usage(
    cutoff_date: NaiveDate,
    cutoff_mtime: SystemTime,
) -> (u64, Vec<ProviderTokenRecord>) {
    let codex_dir = env::var_os("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".codex")));
    let Some(base) = codex_dir else {
        return (0, Vec::new());
    };
    scan_codex_dir(&base, cutoff_date, cutoff_mtime)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use serde_json::json;
    use std::io::Cursor;

    fn fixed_now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap()
    }

    #[test]
    fn parses_cli_version_from_user_agent() {
        assert_eq!(
            parse_cli_version(
                "agy-usage/0.172.0 (Mac OS 26.6.2; arm64) dumb (agy-usage; 0.2.0)"
            )
            .as_deref(),
            Some("0.172.0")
        );
        assert_eq!(
            parse_cli_version("codex/0.118.0-beta.2 (Linux; x86_64)").as_deref(),
            Some("0.118.0-beta.2")
        );
        assert_eq!(parse_cli_version("invalid-agent"), None);
        assert_eq!(parse_cli_version("codex/notaversion"), None);
    }

    #[test]
    fn formats_resets_in_relative_durations() {
        let now = fixed_now();
        let base = now.timestamp();

        assert_eq!(format_resets_in(base - 10, now), "< 1m");
        assert_eq!(format_resets_in(base + 30, now), "< 1m");
        assert_eq!(format_resets_in(base + 12 * 60, now), "12m");
        assert_eq!(format_resets_in(base + 2 * 3600, now), "2h");
        assert_eq!(format_resets_in(base + 2 * 3600 + 15 * 60, now), "2h 15m");
        assert_eq!(format_resets_in(base + 3 * 86_400, now), "3d");
        assert_eq!(format_resets_in(base + 3 * 86_400 + 4 * 3600, now), "3d 4h");
    }

    #[test]
    fn formats_plan_types() {
        assert_eq!(format_plan_type(Some("apiKey"), None).as_deref(), Some("API Key"));
        assert_eq!(format_plan_type(Some("chatgpt"), Some("pro")).as_deref(), Some("Pro"));
        assert_eq!(format_plan_type(Some("chatgpt"), Some("plus")).as_deref(), Some("Plus"));
        assert_eq!(format_plan_type(Some("chatgpt"), Some("team")).as_deref(), Some("Team"));
        assert_eq!(
            format_plan_type(Some("chatgpt"), Some("enterprise")).as_deref(),
            Some("Enterprise")
        );
        assert_eq!(format_plan_type(Some("chatgpt"), None), None);
    }

    #[test]
    fn parses_dual_window_5h_and_7d_quota() {
        let now = fixed_now();
        let init = json!({
            "id": 1,
            "result": { "userAgent": "agy-usage/0.172.0 (Mac OS 26.6.2; arm64)" }
        });
        let account = json!({
            "id": 2,
            "result": {
                "account": {
                    "type": "chatgpt",
                    "email": "dev@example.com",
                    "planType": "plus"
                },
                "requiresOpenaiAuth": true
            }
        });
        let limits = json!({
            "id": 3,
            "result": {
                "rateLimits": {
                    "limitId": "codex",
                    "limitName": null,
                    "primary": {
                        "usedPercent": 12.345,
                        "windowDurationMins": 300,
                        "resetsAt": now.timestamp() + 2 * 3600 + 15 * 60
                    },
                    "secondary": {
                        "usedPercent": 41.0,
                        "windowDurationMins": 10080,
                        "resetsAt": now.timestamp() + 3 * 86_400 + 4 * 3600
                    },
                    "credits": {
                        "hasCredits": false,
                        "unlimited": false,
                        "balance": null
                    },
                    "planType": "plus"
                }
            }
        });

        let snap = parse_rpc_responses(Some(&init), &account, &limits, "/opt/homebrew/bin/codex", now)
            .expect("should parse 5h + 7d snapshot");

        assert_eq!(snap.provider, "codex");
        assert_eq!(snap.source, "official-codex-app-server");
        assert_eq!(snap.cli_version.as_deref(), Some("0.172.0"));
        assert_eq!(snap.account.as_deref(), Some("dev@example.com"));
        assert_eq!(snap.plan.as_deref(), Some("Plus"));
        assert!(!snap.cached);
        assert_eq!(snap.groups.len(), 1);

        let g = &snap.groups[0];
        assert_eq!(g.name, "CODEX MODELS");

        let w5 = g.five_hour.as_ref().expect("5h window");
        assert_eq!(w5.used_percent, 12.35);
        assert_eq!(w5.remaining_percent, 87.65);
        assert_eq!(w5.resets_in.as_deref(), Some("2h 15m"));
        assert_eq!(w5.status_text, "Resets in 2h 15m");

        let w7 = g.weekly.as_ref().expect("7d window");
        assert_eq!(w7.used_percent, 41.0);
        assert_eq!(w7.remaining_percent, 59.0);
        assert_eq!(w7.resets_in.as_deref(), Some("3d 4h"));
        assert_eq!(w7.status_text, "Resets in 3d 4h");
    }

    #[test]
    fn parses_7d_only_pro_payload_with_credits() {
        let now = fixed_now();
        let init = json!({
            "id": 1,
            "result": { "userAgent": "agy-usage/0.172.0 (Mac OS 26.6.2; arm64) dumb" }
        });
        let account = json!({
            "id": 2,
            "result": {
                "account": {
                    "type": "chatgpt",
                    "email": "pro@example.com",
                    "planType": "pro"
                },
                "requiresOpenaiAuth": true
            }
        });
        let limits = json!({
            "id": 3,
            "result": {
                "rateLimits": {
                    "limitId": "codex",
                    "limitName": null,
                    "primary": {
                        "usedPercent": 25,
                        "windowDurationMins": 10080,
                        "resetsAt": now.timestamp() + 46 * 60
                    },
                    "secondary": null,
                    "credits": {
                        "hasCredits": true,
                        "unlimited": false,
                        "balance": "38725.8231520000"
                    },
                    "planType": "pro"
                },
                "rateLimitsByLimitId": {
                    "codex": {
                        "limitId": "codex",
                        "limitName": null,
                        "primary": {
                            "usedPercent": 25,
                            "windowDurationMins": 10080,
                            "resetsAt": now.timestamp() + 46 * 60
                        },
                        "secondary": null,
                        "credits": {
                            "hasCredits": true,
                            "unlimited": false,
                            "balance": "38725.8231520000"
                        },
                        "planType": "pro"
                    }
                }
            }
        });

        let snap = parse_rpc_responses(Some(&init), &account, &limits, "/usr/local/bin/codex", now)
            .expect("should parse 7d-only snapshot");

        assert_eq!(snap.plan.as_deref(), Some("Pro"));
        assert_eq!(snap.groups.len(), 1);
        let g = &snap.groups[0];
        assert!(g.five_hour.is_none());
        let w7 = g.weekly.as_ref().expect("7d window");
        assert_eq!(w7.used_percent, 25.0);
        assert_eq!(w7.remaining_percent, 75.0);
        assert_eq!(w7.resets_in.as_deref(), Some("46m"));
        assert_eq!(w7.status_text, "Resets in 46m · Credits: 38725.82");
    }

    #[test]
    fn sorts_multi_limit_pools_with_codex_first_and_handles_same_slot_tiebreak() {
        let now = fixed_now();
        let account = json!({
            "id": 2,
            "result": {
                "account": { "type": "chatgpt", "email": "multi@example.com", "planType": "team" },
                "requiresOpenaiAuth": true
            }
        });
        let limits = json!({
            "id": 3,
            "result": {
                "rateLimitsByLimitId": {
                    "alpha_spark": {
                        "limitId": "alpha_spark",
                        "limitName": "GPT-5.3-Codex-Spark",
                        "normalModelSlug": "gpt-5.3-codex-spark",
                        "primary": { "usedPercent": 10, "windowDurationMins": 300, "resetsAt": now.timestamp() + 1800 },
                        "secondary": { "usedPercent": 20, "windowDurationMins": 360, "resetsAt": now.timestamp() + 3600 }
                    },
                    "codex": {
                        "limitId": "codex",
                        "limitName": null,
                        "primary": { "usedPercent": 5, "windowDurationMins": 300, "resetsAt": now.timestamp() + 600 },
                        "secondary": { "usedPercent": 30, "windowDurationMins": 10080, "resetsAt": now.timestamp() + 86_400 }
                    }
                }
            }
        });

        let snap = parse_rpc_responses(None, &account, &limits, "/opt/homebrew/bin/codex", now)
            .expect("should parse multi-pool snapshot");

        assert_eq!(snap.plan.as_deref(), Some("Team"));
        assert_eq!(snap.groups.len(), 2);
        // `"codex"` must sort before `"alpha_spark"`.
        assert_eq!(snap.groups[0].name, "CODEX MODELS");
        assert_eq!(snap.groups[1].name, "GPT-5.3-Codex-Spark");
        assert_eq!(snap.groups[1].models, vec!["gpt-5.3-codex-spark"]);
        // Same-slot tiebreak: primary -> five_hour, secondary -> weekly.
        assert_eq!(snap.groups[1].five_hour.as_ref().unwrap().used_percent, 10.0);
        assert_eq!(snap.groups[1].weekly.as_ref().unwrap().used_percent, 20.0);
    }

    #[test]
    fn allows_api_key_mode_with_empty_or_error_rate_limits() {
        let now = fixed_now();
        let account = json!({
            "id": 2,
            "result": {
                "account": { "type": "apiKey" },
                "requiresOpenaiAuth": true
            }
        });
        let empty_limits = json!({
            "id": 3,
            "result": { "rateLimits": null, "rateLimitsByLimitId": {} }
        });
        let snap1 = parse_rpc_responses(None, &account, &empty_limits, "codex", now)
            .expect("apiKey with empty limits should succeed");
        assert_eq!(snap1.provider, "codex");
        assert_eq!(snap1.plan.as_deref(), Some("API Key"));
        assert!(snap1.groups.is_empty());

        let err_limits = json!({
            "id": 3,
            "error": { "code": -32000, "message": "Rate limits unavailable for API key auth" }
        });
        let snap2 = parse_rpc_responses(None, &account, &err_limits, "codex", now)
            .expect("apiKey with rateLimits error should still succeed");
        assert_eq!(snap2.plan.as_deref(), Some("API Key"));
        assert!(snap2.groups.is_empty());
    }

    #[test]
    fn returns_clear_error_when_logged_out() {
        let now = fixed_now();
        let account = json!({
            "id": 2,
            "result": {
                "account": null,
                "requiresOpenaiAuth": true
            }
        });
        let limits = json!({ "id": 3, "result": {} });
        let err = parse_rpc_responses(None, &account, &limits, "codex", now).unwrap_err();
        assert!(
            err.contains("codex login"),
            "expected login guidance, got: {err}"
        );
    }

    #[test]
    fn parses_jsonl_token_usage_record_dedup_and_normalization_without_double_counting() {
        let jsonl = [
            r#"{"timestamp":"2026-12-01T11:09:00.000Z","type":"turn_context","payload":{"model":"gpt-5.3-codex"}}"#,
            // First turn: token_usage_record
            r#"{"timestamp":"2026-12-01T11:09:10.266Z","type":"token_usage_record","payload":{"response_id":"resp_1","usage":{"input_tokens":38627,"cached_input_tokens":7296,"cache_write_input_tokens":0,"output_tokens":147,"reasoning_output_tokens":40,"total_tokens":38774}}}"#,
            // Duplicate response_id must be ignored
            r#"{"timestamp":"2026-12-01T11:09:10.300Z","type":"token_usage_record","payload":{"response_id":"resp_1","usage":{"input_tokens":38627,"cached_input_tokens":7296,"cache_write_input_tokens":0,"output_tokens":147,"reasoning_output_tokens":40,"total_tokens":38774}}}"#,
            // Matching event_msg/token_count in same session must NOT double-count
            r#"{"timestamp":"2026-12-01T11:09:10.267Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":38627,"cached_input_tokens":7296,"output_tokens":147,"reasoning_output_tokens":40,"total_tokens":38774},"last_token_usage":{"input_tokens":38627,"cached_input_tokens":7296,"output_tokens":147,"reasoning_output_tokens":40,"total_tokens":38774}}}}"#,
            // Model switch + second turn
            r#"{"timestamp":"2026-12-01T11:10:00.000Z","type":"turn_context","payload":{"model":"o3-codex"}}"#,
            r#"{"timestamp":"2026-12-01T11:10:05.000Z","type":"token_usage_record","payload":{"response_id":"resp_2","usage":{"input_tokens":1000,"cached_input_tokens":400,"cache_write_input_tokens":0,"output_tokens":200,"reasoning_output_tokens":50,"total_tokens":1200}}}"#,
            // Out-of-range old record must be skipped
            r#"{"timestamp":"2025-01-01T00:00:00.000Z","type":"token_usage_record","payload":{"response_id":"resp_old","usage":{"input_tokens":500,"cached_input_tokens":0,"output_tokens":100,"reasoning_output_tokens":0,"total_tokens":600}}}"#,
        ]
        .join("\n");

        let cutoff = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let records = parse_session_reader(Cursor::new(jsonl), cutoff);
        assert_eq!(records.len(), 2);

        assert_eq!(records[0].model, "gpt-5.3-codex");
        assert_eq!(records[0].input_tokens, 31_331);
        assert_eq!(records[0].cached_input_tokens, 7_296);
        assert_eq!(records[0].output_tokens, 147);
        assert_eq!(records[0].reasoning_tokens, 40);
        assert_eq!(records[0].total_tokens, 38_774);
        assert_eq!(
            records[0].input_tokens + records[0].cached_input_tokens + records[0].output_tokens,
            records[0].total_tokens
        );
        assert_eq!(records[0].turns, 1);

        assert_eq!(records[1].model, "o3-codex");
        assert_eq!(records[1].input_tokens, 600);
        assert_eq!(records[1].cached_input_tokens, 400);
        assert_eq!(records[1].output_tokens, 200);
        assert_eq!(records[1].reasoning_tokens, 50);
        assert_eq!(records[1].total_tokens, 1_200);
    }

    #[test]
    fn parses_legacy_event_msg_token_count_with_consecutive_snapshot_dedup() {
        let jsonl = [
            // No turn_context -> defaults to "codex"
            r#"{"timestamp":"2026-12-01T11:09:10.000Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000,"cached_input_tokens":200,"output_tokens":100,"reasoning_output_tokens":20,"total_tokens":1100},"last_token_usage":{"input_tokens":1000,"cached_input_tokens":200,"output_tokens":100,"reasoning_output_tokens":20,"total_tokens":1100}}}}"#,
            // Consecutive identical total_token_usage snapshot -> must be deduplicated
            r#"{"timestamp":"2026-12-01T11:09:11.000Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000,"cached_input_tokens":200,"output_tokens":100,"reasoning_output_tokens":20,"total_tokens":1100},"last_token_usage":{"input_tokens":1000,"cached_input_tokens":200,"output_tokens":100,"reasoning_output_tokens":20,"total_tokens":1100}}}}"#,
            // Next turn advances total_token_usage -> must be counted
            r#"{"timestamp":"2026-12-01T11:09:20.000Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":2500,"cached_input_tokens":1000,"output_tokens":250,"reasoning_output_tokens":70,"total_tokens":2750},"last_token_usage":{"input_tokens":1500,"cached_input_tokens":800,"output_tokens":150,"reasoning_output_tokens":50,"total_tokens":1650}}}}"#,
        ]
        .join("\n");

        let cutoff = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let records = parse_session_reader(Cursor::new(jsonl), cutoff);
        assert_eq!(records.len(), 2);

        assert_eq!(records[0].model, "codex");
        assert_eq!(records[0].input_tokens, 800);
        assert_eq!(records[0].cached_input_tokens, 200);
        assert_eq!(records[0].output_tokens, 100);
        assert_eq!(records[0].reasoning_tokens, 20);
        assert_eq!(records[0].total_tokens, 1100);

        assert_eq!(records[1].input_tokens, 700);
        assert_eq!(records[1].cached_input_tokens, 800);
        assert_eq!(records[1].output_tokens, 150);
        assert_eq!(records[1].reasoning_tokens, 50);
        assert_eq!(records[1].total_tokens, 1650);
    }

    #[test]
    fn scans_sessions_and_archived_sessions_directories() {
        let base = env::temp_dir().join(format!(
            "agy-usage-codex-scan-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let sess_dir = base.join("sessions").join("2026").join("12").join("01");
        let arch_dir = base.join("archived_sessions");
        fs::create_dir_all(&sess_dir).unwrap();
        fs::create_dir_all(&arch_dir).unwrap();

        let today_iso = Utc::now().to_rfc3339();
        let line1 = json!({
            "timestamp": today_iso,
            "type": "token_usage_record",
            "payload": {
                "response_id": "r1",
                "usage": {
                    "input_tokens": 500,
                    "cached_input_tokens": 100,
                    "output_tokens": 50,
                    "reasoning_output_tokens": 10,
                    "total_tokens": 550
                }
            }
        })
        .to_string();
        let line2 = json!({
            "timestamp": today_iso,
            "type": "token_usage_record",
            "payload": {
                "response_id": "r2",
                "usage": {
                    "input_tokens": 300,
                    "cached_input_tokens": 0,
                    "output_tokens": 25,
                    "reasoning_output_tokens": 0,
                    "total_tokens": 325
                }
            }
        })
        .to_string();

        fs::write(sess_dir.join("rollout-1.jsonl"), format!("{line1}\n")).unwrap();
        fs::write(arch_dir.join("archived-1.jsonl"), format!("{line2}\n")).unwrap();

        let cutoff_date = Local::now().date_naive() - chrono::Duration::days(1);
        let cutoff_mtime = SystemTime::now() - Duration::from_secs(60);
        let (sessions, records) = scan_codex_dir(&base, cutoff_date, cutoff_mtime);

        let _ = fs::remove_dir_all(&base);

        assert_eq!(sessions, 2);
        assert_eq!(records.len(), 2);
        let sum_total: u64 = records.iter().map(|r| r.total_tokens).sum();
        assert_eq!(sum_total, 875);
    }

    #[test]
    fn augmented_path_prepends_codex_parent() {
        let path_env = augmented_path_env(Path::new("/custom/codex-bin/codex"));
        let dirs: Vec<PathBuf> = env::split_paths(&path_env).collect();
        assert_eq!(dirs.first(), Some(&PathBuf::from("/custom/codex-bin")));
        #[cfg(not(windows))]
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
    }

    #[test]
    fn bounded_stderr_collector_returns_first_non_empty_line_and_clips_long_lines() {
        let long_line = "x".repeat(300);
        let payload = format!("\n  \n  {long_line}\nsecond line\n");
        let rx = spawn_stderr_collector(Cursor::new(payload.into_bytes()));
        let snippet = collect_stderr_snippet(Some(rx), Duration::from_secs(1))
            .expect("should capture stderr snippet");
        assert_eq!(snippet.chars().count(), 240);
        assert!(snippet.chars().all(|c| c == 'x'));
    }

    #[test]
    fn bounded_stderr_collector_does_not_hang_when_pipe_stays_open() {
        let (_tx, rx) = mpsc::channel::<String>();
        let started = Instant::now();
        let snippet = collect_stderr_snippet(Some(rx), Duration::from_millis(30));
        assert!(snippet.is_none());
        assert!(
            started.elapsed() < Duration::from_millis(500),
            "collect_stderr_snippet should return promptly on timeout"
        );
    }

    #[test]
    #[ignore = "requires local official codex CLI installation"]
    fn live_smoke_fetch_and_scan_codex() {
        let bin = find_codex_binary(None).expect("local codex binary should be found");
        let snap = fetch_live_quota(None, Duration::from_secs(15))
            .expect("live codex app-server quota fetch should succeed");
        assert_eq!(snap.provider, "codex");
        assert_eq!(snap.source, "official-codex-app-server");
        assert_eq!(snap.agy_binary, bin.to_string_lossy());
        assert!(!snap.cached);

        let today = Local::now().date_naive();
        let cutoff_date = today - chrono::Duration::days(29);
        let cutoff_mtime = SystemTime::now()
            .checked_sub(Duration::from_secs(31 * 86_400))
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let (sessions, records) = scan_local_usage(cutoff_date, cutoff_mtime);
        let total_tokens: u64 = records.iter().map(|r| r.total_tokens).sum();
        println!(
            "LIVE CODEX OK: bin={} version={:?} plan={:?} groups={} sessions_30d={} records={} total_tokens={}",
            snap.agy_binary,
            snap.cli_version,
            snap.plan,
            snap.groups.len(),
            sessions,
            records.len(),
            total_tokens
        );
    }
}
