use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const ACTIVE_WINDOW_SECS: i64 = 45;
const TAIL_BYTES: u64 = 128 * 1024;
const REVERSE_SCAN_CHUNK: usize = 256 * 1024;
/// Reject sentinel/zero dates like "0001-01-01 00:00:00+00:00" (2020-01-01 UTC in ms)
const MIN_VALID_EPOCH_MS: i64 = 1_577_836_800_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentSessionStatus {
    pub provider: String,
    /// Strictly real locally-observable states: "working" | "thinking" | "idle" | "error"
    pub state: String,
    /// Official conversation title / summary read from local SQLite / session index
    pub title: String,
    /// Fine-grained current activity hint (optional)
    pub action: String,
    pub started_at_ms: i64,
    pub state_since_ms: i64,
    pub last_active_ms: i64,
}

#[derive(Clone, Default)]
pub struct SessionTracker {
    /// Remembers stable `(session_key, started_at_ms, last_state, state_since_ms)` so timers stay monotonic.
    session_starts: Arc<Mutex<HashMap<String, (String, i64, String, i64)>>>,
}

impl SessionTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot_for(&self, provider: &str) -> AgentSessionStatus {
        let canonical = normalize_agent_provider(provider);
        let now_ms = now_utc_ms();

        let detected = match canonical {
            "antigravity" => detect_antigravity_session(now_ms),
            "codex" => detect_codex_session(now_ms),
            _ => None,
        };

        match detected {
            Some((session_key, mut st)) => {
                let mut starts = self.session_starts.lock().unwrap();
                if let Some((prev_key, prev_start, prev_state, prev_state_since)) =
                    starts.get(canonical).cloned()
                {
                    if prev_key == session_key
                        && prev_state == st.state
                        && prev_start == st.started_at_ms
                    {
                        st.state_since_ms = prev_state_since;
                    }
                }
                starts.insert(
                    canonical.to_string(),
                    (
                        session_key,
                        st.started_at_ms,
                        st.state.clone(),
                        st.state_since_ms,
                    ),
                );
                st
            }
            None => idle_status(canonical, now_ms),
        }
    }
}

fn normalize_agent_provider(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "codex" => "codex",
        _ => "antigravity",
    }
}

fn idle_status(provider: &str, now_ms: i64) -> AgentSessionStatus {
    AgentSessionStatus {
        provider: provider.to_string(),
        state: "idle".to_string(),
        title: String::new(),
        action: String::new(),
        started_at_ms: now_ms,
        state_since_ms: now_ms,
        last_active_ms: now_ms,
    }
}

pub fn now_utc_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn mtime_ms(meta: &fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn ctime_or_mtime_ms(meta: &fs::Metadata) -> i64 {
    meta.created()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or_else(|| mtime_ms(meta))
}

fn read_tail_string(path: &Path, max_bytes: u64) -> Option<String> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len > max_bytes {
        let _ = f.seek(SeekFrom::End(-(max_bytes as i64)));
    }
    let mut buf = Vec::with_capacity(len.min(max_bytes) as usize);
    f.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn read_head_lines(path: &Path, max_lines: usize) -> Option<Vec<String>> {
    let f = File::open(path).ok()?;
    let mut reader = BufReader::new(f);
    let mut lines = Vec::with_capacity(max_lines);
    for _ in 0..max_lines {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => lines.push(line),
            Err(_) => break,
        }
    }
    Some(lines)
}

fn truncate_clean(s: &str, max_chars: usize) -> String {
    let clean = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (i, ch) in clean.chars().enumerate() {
        if i >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

fn parse_timestamp_ms(s: &str) -> Option<i64> {
    let trimmed = s.trim();
    let parsed = if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        Some(dt.with_timezone(&Utc).timestamp_millis())
    } else {
        // Antigravity SQLite timestamps look like "2026-12-03 09:02:14.5208673+00:00"
        let normalized = trimmed.replacen(' ', "T", 1);
        DateTime::parse_from_rfc3339(&normalized)
            .ok()
            .map(|dt| dt.with_timezone(&Utc).timestamp_millis())
    };
    parsed.filter(|&ms| ms >= MIN_VALID_EPOCH_MS)
}

/// Scans a potentially multi-megabyte JSONL file backwards in 256 KB chunks and returns
/// the first matching JSON line value from EOF for which `matcher` returns `Some(T)`.
/// Pre-filtering by a literal ASCII `needle` makes scanning multi-MB logs sub-millisecond.
fn scan_jsonl_reverse<T, F>(path: &Path, needle: &str, mut matcher: F) -> Option<T>
where
    F: FnMut(&Value) -> Option<T>,
{
    let mut f = File::open(path).ok()?;
    let mut pos = f.metadata().ok()?.len();
    if pos == 0 {
        return None;
    }

    let mut carry: Vec<u8> = Vec::new();
    let mut chunk_buf: Vec<u8> = Vec::new();

    while pos > 0 {
        let read_len = (pos as usize).min(REVERSE_SCAN_CHUNK);
        pos -= read_len as u64;
        f.seek(SeekFrom::Start(pos)).ok()?;

        chunk_buf.resize(read_len, 0);
        f.read_exact(&mut chunk_buf).ok()?;

        let mut combined = Vec::with_capacity(read_len + carry.len());
        combined.extend_from_slice(&chunk_buf);
        combined.extend_from_slice(&carry);

        // If we are not at byte 0, the leading slice before the first '\n' is a partial line.
        let start_offset = if pos > 0 {
            match combined.iter().position(|&b| b == b'\n') {
                Some(nl) => {
                    carry = combined[..nl].to_vec();
                    nl + 1
                }
                None => {
                    // Single line spans more than one chunk; keep accumulating.
                    carry = combined;
                    continue;
                }
            }
        } else {
            carry.clear();
            0
        };

        let text = String::from_utf8_lossy(&combined[start_offset..]);
        for line in text.lines().rev() {
            if !line.contains(needle) {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                if let Some(found) = matcher(&v) {
                    return Some(found);
                }
            }
        }
    }

    if !carry.is_empty() {
        let text = String::from_utf8_lossy(&carry);
        for line in text.lines().rev() {
            if !line.contains(needle) {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                if let Some(found) = matcher(&v) {
                    return Some(found);
                }
            }
        }
    }

    None
}

fn strip_xml_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

// =========================================================================
// 1. ANTIGRAVITY LIVE SESSION & TITLE DETECTOR
//    Reads ~/.gemini/antigravity/conversation_summaries.db (official title,
//    official run status, excluding pty-sandbox probes & child subagents)
//    + conversations/<id>.db `steps` table (step_type 15=thinking, 132=tool)
// =========================================================================
fn detect_antigravity_session(now_ms: i64) -> Option<(String, AgentSessionStatus)> {
    let home = dirs::home_dir()?;
    let agy_root = home.join(".gemini").join("antigravity");
    let summaries_db = agy_root.join("conversation_summaries.db");
    let conv_dir = agy_root.join("conversations");
    let brain_dir = agy_root.join("brain");

    let mut conv_id: Option<String> = None;
    let mut title = String::new();
    let mut summary_running = false;
    let mut last_user_ms: Option<i64> = None;
    let mut last_mod_ms: Option<i64> = None;

    // 1. Primary source: official `conversation_summaries.db`
    if summaries_db.exists() {
        if let Ok(conn) = Connection::open_with_flags(
            &summaries_db,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            let query = "
                SELECT conversation_id, title, status, not_fully_idle, last_modified_time, last_user_input_time
                FROM conversation_summaries
                WHERE COALESCE(parent_conversation_id, '') = ''
                  AND COALESCE(workspace_uris, '') NOT LIKE '%pty-sandbox%'
                  AND COALESCE(title, '') != ''
                ORDER BY last_modified_time DESC
                LIMIT 1
            ";
            if let Ok(mut stmt) = conn.prepare(query) {
                let row = stmt.query_row([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1).unwrap_or_default(),
                        r.get::<_, String>(2).unwrap_or_default(),
                        r.get::<_, i64>(3).unwrap_or(0),
                        r.get::<_, String>(4).unwrap_or_default(),
                        r.get::<_, String>(5).unwrap_or_default(),
                    ))
                });
                if let Ok((cid, ttl, status, not_idle, mod_str, user_str)) = row {
                    conv_id = Some(cid);
                    title = truncate_clean(&ttl, 26);
                    summary_running = status.contains("RUNNING") || not_idle != 0;
                    last_mod_ms = parse_timestamp_ms(&mod_str);
                    last_user_ms = parse_timestamp_ms(&user_str);
                }
            }
        }
    }

    // Fallback: pick most recently modified conversation DB if summaries DB unavailable
    if conv_id.is_none() {
        let mut best: Option<(String, i64)> = None;
        if let Ok(entries) = fs::read_dir(&conv_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) != Some("db") {
                    continue;
                }
                if let Ok(meta) = fs::metadata(&p) {
                    let mt = mtime_ms(&meta);
                    let stem = p.file_stem()?.to_string_lossy().into_owned();
                    if best.as_ref().map(|b| mt > b.1).unwrap_or(true) {
                        best = Some((stem, mt));
                    }
                }
            }
        }
        if let Some((cid, mt)) = best {
            conv_id = Some(cid);
            last_mod_ms = Some(mt);
        }
    }

    let cid = conv_id?;
    let db_path = conv_dir.join(format!("{cid}.db"));
    let tr_path = brain_dir
        .join(&cid)
        .join(".system_generated")
        .join("logs")
        .join("transcript.jsonl");

    // Determine freshest filesystem timestamp across DB, WAL, and transcript.jsonl
    let mut last_active_ms = last_mod_ms.unwrap_or(0);
    let mut file_created_ms = now_ms;
    for path in [
        db_path.clone(),
        PathBuf::from(format!("{}-wal", db_path.display())),
        tr_path.clone(),
    ] {
        if let Ok(meta) = fs::metadata(&path) {
            last_active_ms = last_active_ms.max(mtime_ms(&meta));
            file_created_ms = file_created_ms.min(ctime_or_mtime_ms(&meta));
        }
    }
    if last_active_ms == 0 {
        last_active_ms = now_ms;
    }

    let age_secs = (now_ms - last_active_ms) / 1000;
    let mut state = if summary_running {
        "working".to_string()
    } else {
        "idle".to_string()
    };
    let mut action = String::new();

    // 2. Inspect live step state in conversations/<id>.db (`steps` table):
    //    status=2 => running right now; step_type=15 => planner/thinking, step_type=132 => tool execution
    if db_path.exists() {
        if let Ok(conn) = Connection::open_with_flags(
            &db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            if let Ok(mut stmt) =
                conn.prepare("SELECT step_type, status FROM steps ORDER BY idx DESC LIMIT 4")
            {
                let rows: Vec<(i64, i64)> = stmt
                    .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
                    .ok()
                    .map(|it| it.flatten().collect())
                    .unwrap_or_default();

                if let Some(&(stype, status)) = rows.first() {
                    if status == 2 || status == 1 {
                        if stype == 15 {
                            state = "thinking".to_string();
                        } else {
                            state = "working".to_string();
                        }
                    } else if status == 3 && !summary_running {
                        // Latest step finished; only stay active if file is actively flushing (< 6s)
                        if age_secs > 6 {
                            state = "idle".to_string();
                        }
                    }
                }
            }
        }
    }

    // 3. Find latest USER_INPUT timestamp across full transcript.jsonl (handles >32KB turns)
    //    and latest tool action from the tail.
    let mut transcript_user_ms: Option<i64> = None;
    if tr_path.exists() {
        if let Some((ts, fallback_ttl)) =
            scan_jsonl_reverse(&tr_path, "\"USER_INPUT\"", |v| {
                if v.get("type").and_then(|t| t.as_str()) != Some("USER_INPUT") {
                    return None;
                }
                let ts = v
                    .get("created_at")
                    .and_then(|t| t.as_str())
                    .and_then(parse_timestamp_ms);
                let ttl = v
                    .get("content")
                    .and_then(|c| c.as_str())
                    .map(|c| truncate_clean(&strip_xml_tags(c), 26))
                    .unwrap_or_default();
                Some((ts, ttl))
            })
        {
            transcript_user_ms = ts;
            if title.is_empty() && !fallback_ttl.is_empty() {
                title = fallback_ttl;
            }
        }

        if let Some(tail) = read_tail_string(&tr_path, TAIL_BYTES) {
            let lines: Vec<&str> = tail.lines().filter(|l| l.trim().starts_with('{')).collect();
            for line in lines.iter().rev().take(16) {
                let Ok(v) = serde_json::from_str::<Value>(line) else {
                    continue;
                };
                if v.get("type").and_then(|t| t.as_str()) == Some("PLANNER_RESPONSE") {
                    if let Some(calls) = v.get("tool_calls").and_then(|c| c.as_array()) {
                        if let Some(last_call) = calls.last() {
                            if let Some(name) = last_call.get("name").and_then(|n| n.as_str()) {
                                action = humanize_tool(name);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    let turn_started_ms = match (last_user_ms, transcript_user_ms) {
        (Some(a), Some(b)) => a.max(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => file_created_ms,
    }
    .min(now_ms);

    // Safety guard: if stale > 120s without file writes, never stay stuck in running
    if age_secs > 120 && !summary_running {
        state = "idle".to_string();
    }

    let state_since_ms = if state == "idle" {
        last_active_ms
    } else {
        turn_started_ms
    };

    Some((
        cid,
        AgentSessionStatus {
            provider: "antigravity".to_string(),
            state,
            title,
            action,
            started_at_ms: turn_started_ms,
            state_since_ms,
            last_active_ms,
        },
    ))
}

// =========================================================================
// 2. CODEX LIVE SESSION & TITLE DETECTOR
//    Reads ~/.codex/sessions/**/rollout-*.jsonl (official events: task_started,
//    reasoning, custom_tool_call, function_call, task_complete)
//    + ~/.codex/session_index.jsonl (official AI-generated `thread_name`)
// =========================================================================
fn detect_codex_session(now_ms: i64) -> Option<(String, AgentSessionStatus)> {
    let base = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".codex")))?;
    let sessions_dir = base.join("sessions");
    let latest = find_latest_jsonl(&sessions_dir, 4)?;
    let meta = fs::metadata(&latest).ok()?;
    let last_active_ms = mtime_ms(&meta);
    let created_ms = ctime_or_mtime_ms(&meta);
    let age_secs = (now_ms - last_active_ms) / 1000;

    let mut session_id = latest
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut started_ms = created_ms;
    let mut fallback_prompt = String::new();

    // 1. Read session_meta & first real user prompt from head (BufReader handles large base_instructions)
    if let Some(lines) = read_head_lines(&latest, 30) {
        for line in &lines {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let typ = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if typ == "session_meta" {
                if let Some(id) = v
                    .pointer("/payload/id")
                    .or_else(|| v.pointer("/payload/session_id"))
                    .and_then(|s| s.as_str())
                {
                    session_id = id.to_string();
                }
                if let Some(ts) = v
                    .pointer("/payload/timestamp")
                    .or_else(|| v.get("timestamp"))
                    .and_then(|t| t.as_str())
                    .and_then(parse_timestamp_ms)
                {
                    started_ms = ts;
                }
            } else if fallback_prompt.is_empty()
                && typ == "response_item"
                && v.pointer("/payload/type").and_then(|t| t.as_str()) == Some("message")
                && v.pointer("/payload/role").and_then(|r| r.as_str()) == Some("user")
            {
                if let Some(arr) = v.pointer("/payload/content").and_then(|c| c.as_array()) {
                    for part in arr {
                        if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                            let trimmed = txt.trim();
                            // Skip Codex injected <environment_context> / <permissions> blocks
                            if trimmed.starts_with('<') {
                                continue;
                            }
                            let clean = strip_xml_tags(trimmed);
                            if !clean.is_empty() {
                                fallback_prompt = truncate_clean(&clean, 26);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Look up official AI-generated `thread_name` from ~/.codex/session_index.jsonl
    let mut title = lookup_codex_thread_title(&base, &session_id).unwrap_or_default();
    if title.is_empty() {
        title = fallback_prompt;
    }

    // 3. Inspect tail events for exact real state (task_complete / reasoning / custom_tool_call)
    let mut state = if age_secs <= ACTIVE_WINDOW_SECS {
        "working".to_string()
    } else {
        "idle".to_string()
    };
    let mut action = String::new();
    // Scan backwards across the full rollout file for the latest task_started timestamp
    // (a single Codex turn can easily produce >500 KB of tool output, exceeding TAIL_BYTES).
    let mut turn_started_ms = find_latest_codex_turn_start(&latest)
        .unwrap_or(started_ms)
        .min(now_ms);

    if let Some(tail) = read_tail_string(&latest, TAIL_BYTES) {
        let lines: Vec<&str> = tail.lines().filter(|l| l.trim().starts_with('{')).collect();

        // Determine current state from most recent meaningful event
        for line in lines.iter().rev().take(24) {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let typ = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
            let sub = v
                .pointer("/payload/type")
                .and_then(|t| t.as_str())
                .unwrap_or("");

            if typ == "event_msg" && (sub == "task_complete" || sub == "turn_complete") {
                state = "idle".to_string();
                break;
            }
            if typ == "response_item"
                && (sub == "custom_tool_call" || sub == "function_call")
            {
                if let Some(name) = v.pointer("/payload/name").and_then(|n| n.as_str()) {
                    action = humanize_tool(name);
                }
                if age_secs <= ACTIVE_WINDOW_SECS {
                    state = "working".to_string();
                }
                break;
            }
            if typ == "response_item" && sub == "reasoning" {
                if age_secs <= ACTIVE_WINDOW_SECS {
                    state = "thinking".to_string();
                }
                break;
            }
            if typ == "event_msg" && sub == "task_started" {
                if let Some(ts) = v
                    .get("timestamp")
                    .and_then(|t| t.as_str())
                    .and_then(parse_timestamp_ms)
                {
                    turn_started_ms = turn_started_ms.max(ts).min(now_ms);
                }
                if age_secs <= ACTIVE_WINDOW_SECS {
                    state = "thinking".to_string();
                }
                break;
            }
        }
    }

    let state_since_ms = if state == "idle" {
        last_active_ms
    } else {
        turn_started_ms
    };

    Some((
        session_id,
        AgentSessionStatus {
            provider: "codex".to_string(),
            state,
            title,
            action,
            started_at_ms: turn_started_ms,
            state_since_ms,
            last_active_ms,
        },
    ))
}

fn lookup_codex_thread_title(codex_home: &Path, session_id: &str) -> Option<String> {
    let idx_path = codex_home.join("session_index.jsonl");
    if idx_path.exists() {
        if let Some(tail) = read_tail_string(&idx_path, 64 * 1024) {
            for line in tail.lines().rev() {
                let Ok(v) = serde_json::from_str::<Value>(line) else {
                    continue;
                };
                if v.get("id").and_then(|x| x.as_str()) == Some(session_id) {
                    if let Some(name) = v.get("thread_name").and_then(|x| x.as_str()) {
                        let clean = truncate_clean(name, 26);
                        if !clean.is_empty() {
                            return Some(clean);
                        }
                    }
                }
            }
        }
    }

    // Secondary fallback: state_5.sqlite `threads.title`
    let sqlite_path = codex_home.join("state_5.sqlite");
    if sqlite_path.exists() {
        if let Ok(conn) = Connection::open_with_flags(
            &sqlite_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            if let Ok(ttl) = conn.query_row(
                "SELECT title FROM threads WHERE id = ?1 LIMIT 1",
                [session_id],
                |r| r.get::<_, String>(0),
            ) {
                let clean = truncate_clean(&strip_xml_tags(&ttl), 26);
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
    }
    None
}

fn find_latest_jsonl(dir: &Path, max_depth: usize) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }
    let mut best: Option<(PathBuf, i64)> = None;
    walk_jsonl(dir, max_depth, &mut best);
    best.map(|(p, _)| p)
}

fn walk_jsonl(dir: &Path, depth: usize, best: &mut Option<(PathBuf, i64)>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_jsonl(&p, depth - 1, best);
        } else if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Ok(meta) = fs::metadata(&p) {
                let mt = mtime_ms(&meta);
                if best.as_ref().map(|b| mt > b.1).unwrap_or(true) {
                    *best = Some((p, mt));
                }
            }
        }
    }
}

fn humanize_tool(name: &str) -> String {
    let low = name.to_ascii_lowercase();
    if low.contains("run_command") || low.contains("bash") || low.contains("shell") || low.contains("exec") {
        "执行命令".to_string()
    } else if low.contains("edit") || low.contains("write") || low.contains("patch") {
        "编写代码".to_string()
    } else if low.contains("read") || low.contains("view") {
        "阅读文件".to_string()
    } else if low.contains("search") || low.contains("grep") || low.contains("find") {
        "检索代码".to_string()
    } else if low.contains("browser") {
        "浏览网页".to_string()
    } else {
        truncate_clean(name, 16)
    }
}

fn find_latest_codex_turn_start(rollout_path: &Path) -> Option<i64> {
    scan_jsonl_reverse(rollout_path, "\"task_started\"", |v| {
        if v.get("type").and_then(|t| t.as_str()) == Some("event_msg")
            && v.pointer("/payload/type").and_then(|t| t.as_str()) == Some("task_started")
        {
            return v
                .get("timestamp")
                .and_then(|t| t.as_str())
                .and_then(parse_timestamp_ms);
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parse_timestamp_rejects_sqlite_zero_date_sentinel() {
        assert_eq!(parse_timestamp_ms("0001-01-01 00:00:00+00:00"), None);
        assert_eq!(parse_timestamp_ms("0001-01-01T00:00:00Z"), None);
        assert!(parse_timestamp_ms("2026-12-04 04:58:35.0478903+00:00").is_some());
        assert!(parse_timestamp_ms("2026-12-04T04:53:47.266Z").is_some());
    }

    #[test]
    fn reverse_scan_finds_codex_task_started_beyond_700kb_tail() {
        let tmp = std::env::temp_dir().join(format!(
            "vibebar_test_codex_turn_{}.jsonl",
            std::process::id()
        ));
        {
            let mut f = File::create(&tmp).unwrap();
            writeln!(
                f,
                r#"{{"timestamp":"2026-12-04T04:08:37.822Z","type":"event_msg","payload":{{"type":"task_started"}}}}"#
            )
            .unwrap();
            writeln!(
                f,
                r#"{{"timestamp":"2026-12-04T04:53:47.266Z","type":"event_msg","payload":{{"type":"task_started"}}}}"#
            )
            .unwrap();
            // Write ~780 KB of tool outputs after task_started (spanning >3 reverse chunks)
            let filler = "x".repeat(4000);
            for _ in 0..195 {
                writeln!(
                    f,
                    r#"{{"timestamp":"2026-12-04T04:59:17.000Z","type":"response_item","payload":{{"type":"custom_tool_call_output","output":"{filler}"}}}}"#
                )
                .unwrap();
            }
        }
        let found = find_latest_codex_turn_start(&tmp);
        let _ = fs::remove_file(&tmp);
        assert_eq!(
            found,
            parse_timestamp_ms("2026-12-04T04:53:47.266Z")
        );
    }

    #[test]
    fn reverse_scan_finds_antigravity_user_input_beyond_32kb() {
        let tmp = std::env::temp_dir().join(format!(
            "vibebar_test_agy_turn_{}.jsonl",
            std::process::id()
        ));
        {
            let mut f = File::create(&tmp).unwrap();
            writeln!(
                f,
                r#"{{"type":"USER_INPUT","created_at":"2026-12-04T04:58:35Z","content":"test bug"}}"#
            )
            .unwrap();
            let filler = "y".repeat(2500);
            for _ in 0..30 {
                writeln!(
                    f,
                    r#"{{"type":"GENERIC","created_at":"2026-12-04T04:59:00Z","content":"{filler}"}}"#
                )
                .unwrap();
            }
        }
        let found = scan_jsonl_reverse(&tmp, "\"USER_INPUT\"", |v| {
            if v.get("type").and_then(|t| t.as_str()) == Some("USER_INPUT") {
                return v
                    .get("created_at")
                    .and_then(|t| t.as_str())
                    .and_then(parse_timestamp_ms);
            }
            None
        });
        let _ = fs::remove_file(&tmp);
        assert_eq!(found, parse_timestamp_ms("2026-12-04T04:58:35Z"));
    }
}
