use crate::agent_sessions::{now_utc_ms, AgentSessionStatus, SessionTracker};
use crate::pty_quota::QuotaSnapshot;
use crate::storage::{self, PROVIDER_ANTIGRAVITY, PROVIDER_CODEX};
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::stream::Stream;
use serde::Serialize;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

pub const DEFAULT_LAN_PORT: u16 = 17890;

// Embedded static assets so GitHub Actions release binaries (.msi/.exe/.dmg) work 100% standalone
const EMBED_STUDIO_HTML: &[u8] = include_bytes!("../../ui/studio.html");
const EMBED_STUDIO_CSS: &[u8] = include_bytes!("../../ui/studio.css");
const EMBED_STUDIO_JS: &[u8] = include_bytes!("../../ui/studio.js");
const EMBED_MANIFEST_JSON: &[u8] = include_bytes!("../../ui/manifest.json");
const EMBED_THREE_JS: &[u8] = include_bytes!("../../ui/vendor/three.min.js");
const EMBED_SFX_WORKING: &[u8] = include_bytes!("../../ui/sfx/working.wav");
const EMBED_SFX_DONE: &[u8] = include_bytes!("../../ui/sfx/done.wav");
const EMBED_SFX_ERROR: &[u8] = include_bytes!("../../ui/sfx/error.wav");

#[derive(Debug, Clone, Serialize)]
pub struct StudioQuotaSummary {
    pub weekly_pct: Option<f64>,
    pub weekly_reset: Option<String>,
    /// 0.0 (just reset) -> 1.0 (imminent reset) across the 7-day cycle
    pub weekly_cycle_progress: Option<f64>,
    pub five_hour_pct: Option<f64>,
    pub five_hour_reset: Option<String>,
    /// 0.0 (just reset) -> 1.0 (imminent reset) across the 5-hour cycle
    pub five_hour_cycle_progress: Option<f64>,
    pub plan: Option<String>,
    pub fetched_at: Option<String>,
    pub has_live_data: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudioAgentCard {
    pub id: String,
    pub display_name: String,
    pub subtitle: String,
    pub quota: StudioQuotaSummary,
    pub session: AgentSessionStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudioPayload {
    pub server_time_ms: i64,
    pub host_name: String,
    pub agents: Vec<StudioAgentCard>,
}

pub type QuotaProviderFn = Arc<dyn Fn(&str) -> Option<QuotaSnapshot> + Send + Sync>;

#[derive(Clone)]
pub struct LanServerState {
    pub dev_ui_dir: Option<PathBuf>,
    pub sessions: SessionTracker,
    pub quota_fn: QuotaProviderFn,
    pub tx: broadcast::Sender<String>,
}

impl LanServerState {
    pub fn build_payload(&self) -> StudioPayload {
        let now_ms = now_utc_ms();
        let specs = [
            (PROVIDER_ANTIGRAVITY, "Gemini", "Antigravity"),
            (PROVIDER_CODEX, "OpenAI", "Codex"),
        ];

        let mut agents = Vec::with_capacity(specs.len());
        for (id, display_name, subtitle) in specs {
            let snap = (self.quota_fn)(id).or_else(|| storage::load_cached_snapshot_for(id));
            let quota = summarize_quota(snap.as_ref());
            let mut session = self.sessions.snapshot_for(id);

            // Reflect exhausted 5H window when idle
            if let Some(fh) = quota.five_hour_pct {
                if fh <= 0.5 && session.state == "idle" {
                    session.state = "error".to_string();
                }
            }

            agents.push(StudioAgentCard {
                id: id.to_string(),
                display_name: display_name.to_string(),
                subtitle: subtitle.to_string(),
                quota,
                session,
            });
        }

        let host_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "VibeBar Host".to_string());

        StudioPayload {
            server_time_ms: now_ms,
            host_name,
            agents,
        }
    }
}

fn parse_duration_secs(raw: Option<&str>) -> Option<f64> {
    let text = raw?.trim();
    if text.is_empty() {
        return None;
    }
    let mut total = 0.0_f64;
    let mut matched = false;
    let mut num_buf = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            num_buf.push(ch);
        } else if !num_buf.is_empty() {
            let val: f64 = num_buf.parse().unwrap_or(0.0);
            num_buf.clear();
            match ch.to_ascii_lowercase() {
                'd' => {
                    total += val * 86400.0;
                    matched = true;
                }
                'h' => {
                    total += val * 3600.0;
                    matched = true;
                }
                'm' => {
                    total += val * 60.0;
                    matched = true;
                }
                's' => {
                    total += val;
                    matched = true;
                }
                _ => {}
            }
        }
    }
    matched.then_some(total)
}

fn summarize_quota(snap: Option<&QuotaSnapshot>) -> StudioQuotaSummary {
    let Some(s) = snap else {
        return StudioQuotaSummary {
            weekly_pct: None,
            weekly_reset: None,
            weekly_cycle_progress: None,
            five_hour_pct: None,
            five_hour_reset: None,
            five_hour_cycle_progress: None,
            plan: None,
            fetched_at: None,
            has_live_data: false,
        };
    };

    let mut weekly_pct: Option<f64> = None;
    let mut weekly_reset: Option<String> = None;
    let mut five_hour_pct: Option<f64> = None;
    let mut five_hour_reset: Option<String> = None;

    for g in &s.groups {
        if let Some(w) = &g.weekly {
            if weekly_pct.map(|cur| w.remaining_percent < cur).unwrap_or(true) {
                weekly_pct = Some(w.remaining_percent);
                weekly_reset = w.resets_in.clone().or_else(|| Some(w.status_text.clone()));
            }
        }
        if let Some(f) = &g.five_hour {
            if five_hour_pct
                .map(|cur| f.remaining_percent < cur)
                .unwrap_or(true)
            {
                five_hour_pct = Some(f.remaining_percent);
                five_hour_reset = f.resets_in.clone().or_else(|| Some(f.status_text.clone()));
            }
        }
    }

    let weekly_cycle_progress = parse_duration_secs(weekly_reset.as_deref())
        .map(|rem| (1.0 - (rem / (7.0 * 86400.0))).clamp(0.0, 1.0));
    let five_hour_cycle_progress = parse_duration_secs(five_hour_reset.as_deref())
        .map(|rem| (1.0 - (rem / (5.0 * 3600.0))).clamp(0.0, 1.0));

    StudioQuotaSummary {
        weekly_pct,
        weekly_reset,
        weekly_cycle_progress,
        five_hour_pct,
        five_hour_reset,
        five_hour_cycle_progress,
        plan: s.plan.clone(),
        fetched_at: Some(s.fetched_at.clone()),
        has_live_data: weekly_pct.is_some() || five_hour_pct.is_some(),
    }
}

pub fn dev_ui_override_dir() -> Option<PathBuf> {
    std::env::var("VIBEBAR_UI_DIR")
        .ok()
        .map(PathBuf::from)
        .filter(|pb| pb.join("studio.html").exists())
}

pub fn configured_port() -> u16 {
    std::env::var("VIBEBAR_LAN_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(DEFAULT_LAN_PORT)
}

pub fn build_router(state: LanServerState) -> Router {
    Router::new()
        .route("/", get(serve_studio_html))
        .route("/studio", get(serve_studio_html))
        .route("/manifest.json", get(serve_manifest))
        .route("/studio.css", get(serve_studio_css))
        .route("/studio.js", get(serve_studio_js))
        .route("/vendor/three.min.js", get(serve_three_js))
        .route("/sfx/working.wav", get(serve_sfx_working))
        .route("/sfx/done.wav", get(serve_sfx_done))
        .route("/sfx/error.wav", get(serve_sfx_error))
        .route("/api/studio", get(api_studio))
        .route("/api/events", get(api_events))
        .with_state(state)
}

pub fn spawn_lan_server(quota_fn: QuotaProviderFn) -> LanServerState {
    let (tx, _) = broadcast::channel::<String>(32);
    let state = LanServerState {
        dev_ui_dir: dev_ui_override_dir(),
        sessions: SessionTracker::new(),
        quota_fn,
        tx,
    };

    let port = configured_port();
    let server_state = state.clone();
    let poll_state = state.clone();

    tauri::async_runtime::spawn(async move {
        let mut last_sig = String::new();
        let mut ticker = tokio::time::interval(Duration::from_secs(2));
        loop {
            ticker.tick().await;
            let st = poll_state.clone();
            if let Ok(payload) = tokio::task::spawn_blocking(move || st.build_payload()).await {
                if let Ok(json) = serde_json::to_string(&payload) {
                    let sig = format!(
                        "{:?}",
                        payload
                            .agents
                            .iter()
                            .map(|a| (
                                &a.id,
                                &a.session.state,
                                &a.session.title,
                                &a.session.action,
                                a.session.started_at_ms,
                                a.quota.weekly_pct,
                                a.quota.five_hour_pct,
                                &a.quota.weekly_reset,
                                &a.quota.five_hour_reset
                            ))
                            .collect::<Vec<_>>()
                    );
                    if sig != last_sig {
                        last_sig = sig;
                        let _ = poll_state.tx.send(json);
                    }
                }
            }
        }
    });

    tauri::async_runtime::spawn(async move {
        let app = build_router(server_state);
        let addr = SocketAddr::from(([0, 0, 0, 0], port));
        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                eprintln!("[VibeBar LAN Studio] Listening on http://0.0.0.0:{port}");
                let _ = axum::serve(listener, app).await;
            }
            Err(err) => {
                eprintln!("[VibeBar LAN Studio] Failed to bind port {port}: {err}");
            }
        }
    });

    state
}

async fn api_studio(State(state): State<LanServerState>) -> Json<StudioPayload> {
    let st = state.clone();
    let payload = tokio::task::spawn_blocking(move || st.build_payload())
        .await
        .unwrap_or_else(|_| state.build_payload());
    Json(payload)
}

async fn api_events(
    State(state): State<LanServerState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let initial = serde_json::to_string(&state.build_payload()).unwrap_or_default();
    let rx = state.tx.subscribe();

    let init_stream = futures_util::stream::once(async move {
        Ok::<Event, Infallible>(Event::default().event("studio").data(initial))
    });

    let live_stream = BroadcastStream::new(rx).filter_map(|res| match res {
        Ok(data) => Some(Ok::<Event, Infallible>(Event::default().event("studio").data(data))),
        Err(_) => None,
    });

    Sse::new(init_stream.chain(live_stream)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(10))
            .text("ping"),
    )
}

fn serve_asset(
    dev_dir: &Option<PathBuf>,
    rel_path: &str,
    embedded: &'static [u8],
    content_type: &'static str,
    cache: &'static str,
) -> Response {
    if let Some(dir) = dev_dir {
        if let Ok(bytes) = std::fs::read(dir.join(rel_path)) {
            return (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                bytes,
            )
                .into_response();
        }
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, cache),
        ],
        embedded,
    )
        .into_response()
}

async fn serve_studio_html(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "studio.html",
        EMBED_STUDIO_HTML,
        "text/html; charset=utf-8",
        "no-cache",
    )
}

async fn serve_manifest(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "manifest.json",
        EMBED_MANIFEST_JSON,
        "application/manifest+json; charset=utf-8",
        "no-cache",
    )
}

async fn serve_studio_css(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "studio.css",
        EMBED_STUDIO_CSS,
        "text/css; charset=utf-8",
        "no-cache",
    )
}

async fn serve_studio_js(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "studio.js",
        EMBED_STUDIO_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_three_js(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "vendor/three.min.js",
        EMBED_THREE_JS,
        "application/javascript; charset=utf-8",
        "public, max-age=86400",
    )
}

async fn serve_sfx_working(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "sfx/working.wav",
        EMBED_SFX_WORKING,
        "audio/wav",
        "public, max-age=86400",
    )
}

async fn serve_sfx_done(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "sfx/done.wav",
        EMBED_SFX_DONE,
        "audio/wav",
        "public, max-age=86400",
    )
}

async fn serve_sfx_error(State(state): State<LanServerState>) -> Response {
    serve_asset(
        &state.dev_ui_dir,
        "sfx/error.wav",
        EMBED_SFX_ERROR,
        "audio/wav",
        "public, max-age=86400",
    )
}
