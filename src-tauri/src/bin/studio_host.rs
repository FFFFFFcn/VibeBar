use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use vibebar_lib::agent_sessions::SessionTracker;
use vibebar_lib::lan_server::{
    build_router, configured_port, dev_ui_override_dir, LanServerState,
};
use vibebar_lib::storage;

#[tokio::main]
async fn main() {
    let port = configured_port();
    let (tx, _) = broadcast::channel::<String>(32);

    let state = LanServerState {
        dev_ui_dir: dev_ui_override_dir(),
        sessions: SessionTracker::new(),
        quota_fn: Arc::new(|provider_id: &str| storage::load_cached_snapshot_for(provider_id)),
        tx,
    };

    let poll_state = state.clone();
    tokio::spawn(async move {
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

    println!("VibeBar Studio LAN Host listening on http://0.0.0.0:{port}/");

    let app = build_router(state);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind LAN studio port");

    axum::serve(listener, app)
        .await
        .expect("LAN studio server error");
}
