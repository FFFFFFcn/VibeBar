<p align="center">
  <img src="./assets/readme/preview.png" width="100%" alt="VibeBar — Swiss Alabaster Bento desktop dashboard showing 180-degree segmented quota arc, hatched capsule token chart, official quota pools, and model leaderboard">
</p>

<h1 align="center">VibeBar</h1>

<p align="center">
  <strong>Lightweight cross-platform tray monitor for Antigravity, OpenAI Codex, and Claude Code quotas &amp; offline local token consumption — strictly via unmodified official CLIs.</strong>
</p>

<p align="center">
  <strong>English</strong> · <a href="./README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="#highlights">Highlights</a> ·
  <a href="#how-vibebar-queries-each-provider">How It Queries</a> ·
  <a href="#prerequisites-install--sign-in-to-official-clis">CLI Setup</a> ·
  <a href="#why-zero-oauth">Why Zero-OAuth</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#safety-guardrails">Safety</a>
</p>

---

## Highlights

- **Native Rust + Tauri v2** (zero `node_modules`, zero frontend bundler, instant startup, ~9 MB app bundle).
- **Zero-OAuth Multi-CLI Support**: One menu bar / system tray app for **Google Antigravity (`agy`)**, **OpenAI Codex (`codex`)**, and **Anthropic Claude Code (`claude`)** — auto-detects installed CLIs, refreshes in parallel, switches providers in one click, and lets you choose which provider displays in your menu bar.
- **Swiss Alabaster Bento Dashboard**:
  - **Live Quota Health**: 180° segmented vermilion arc gauge with instant **5-Hour / Weekly** switching, subscription tier badges, reset countdowns, and a high-contrast obsidian pool summary card.
  - **Offline Token Analytics**: Pure read-only scanner for **Today / 7D / 30D** usage across **Antigravity**, **Gemini CLI**, **Codex**, and **Claude Code** with an interactive **diagonal-hatched capsule bar chart**, average reference line, Input / Output / Thinking / Cache breakdown, and Top Models leaderboard.
  - **Low-Quota Threshold Alerts**: Configurable thresholds (`20%` / `10%` / `5%`) with in-app toasts and non-focus-stealing floating desktop toast popups when collapsed to the tray (per-provider deduplication + auto re-arm on recovery).
- **Native Tray UX & Smart i18n**: Auto-detects OS language (**English** with `B/M/K` units · **简体中文** with native `亿/万` units via `sys-locale`), one-click email privacy mask, multi-monitor DPI-aware popover, and optional macOS menu bar percentage title.

---

## How VibeBar Queries Each Provider

VibeBar **never** sends HTTP requests itself and **never** reads your OS Keychain or OAuth tokens. Every provider is queried through its **official local CLI binary** for live quota, combined with **pure offline local log scanning** for token history:

| Provider | Official CLI | Live Quota Query Method (Zero-OAuth) | Offline Local Token Log Source (Read-Only) |
|---|---|---|---|
| **Google Antigravity** | `agy` | Spawns unmodified `agy` inside an isolated `portable-pty` + `vt100` (`55×180`) sandbox, invokes `/usage` (plus session-only official `statusLine` for subscription tier), parses the rendered screen, and exits cleanly via RAII `ChildGuard`. | `~/.gemini/antigravity/conversations/*.db` (`gen_metadata` protobuf) + `transcript.jsonl`, plus Gemini CLI `~/.gemini/tmp/*/chats/session-*.json` |
| **OpenAI Codex** | `codex` | Spawns official `codex app-server --stdio` and exchanges standard local JSON-RPC (`initialize`, `account/read`, `account/rateLimits/read`) over stdio pipes. | `~/.codex/sessions/` &amp; `~/.codex/archived_sessions/` (respects `CODEX_HOME`) |
| **Anthropic Claude Code** | `claude` | Runs official `claude auth status` and `claude -p "/usage" --output-format json --no-session-persistence --strict-mcp-config --setting-sources ""` (never passes `--bare`, preserving your official CLI session). | `~/.claude/projects/**/*.jsonl` including nested subagent logs with global `message.id` deduplication (respects `CLAUDE_CONFIG_DIR`) |

> **API Key / Cloud Provider users**: If your `codex` or `claude` CLI is signed in via an API Key (or Bedrock / Vertex / Foundry) rather than a consumer subscription, VibeBar automatically switches the quota gauge to **API Key Mode** while keeping full **Offline Token Analytics** active.

---

## Prerequisites: Install & Sign In to Official CLIs

> [!IMPORTANT]
> Because VibeBar is **100% Zero-OAuth**, it relies on the official CLIs installed and signed in on your machine. **You do NOT need all three** — install only the ones you actually use, and VibeBar will automatically detect them.
>
> If a CLI is not installed or not signed in yet, VibeBar will display a setup prompt inside the dashboard. Follow the steps below in your terminal first, then click **Refresh** in VibeBar:

### 1. Google Antigravity (`agy`)
- **Install**: Download and install the official [Antigravity CLI (`agy`)](https://antigravity.google).
- **Sign in**: Run `agy` in your terminal and complete the official Google sign-in flow.
- **Verify**: Run `agy` and type `/usage` to confirm your quota panel renders.

### 2. OpenAI Codex (`codex`)
- **Install**:
  ```bash
  npm i -g @openai/codex
  ```
- **Sign in**:
  ```bash
  codex login
  ```
- **Verify**: Ensure `codex --version` works in your terminal (ChatGPT Plus / Pro / Team / Enterprise subscription for quota windows, or API key for local token analytics).

### 3. Anthropic Claude Code (`claude`)
- **Install**:
  ```bash
  npm i -g @anthropic-ai/claude-code
  ```
- **Sign in**:
  ```bash
  claude auth login
  ```
- **Verify**: Run `claude auth status` to confirm `"loggedIn": true`.

> **Custom binary paths**: VibeBar automatically searches your system `PATH` as well as common `nvm`, `fnm`, Homebrew, and npm global locations. If you installed any CLI in a custom directory, open **Settings → CLI Paths** inside VibeBar to specify its path manually.

---

## Why Zero-OAuth?

<p align="center">
  <img src="./assets/readme/comparison.svg" width="100%" alt="Comparison between risky direct OAuth quota trackers and VibeBar running unmodified official CLIs locally">
</p>

Third-party quota tools that extract personal OAuth tokens from your OS Keychain and embed official client secrets to poll internal endpoints directly risk violating provider Terms of Service. **VibeBar takes a strictly verifiable alternative:** inspect [`src-tauri/Cargo.toml`](./src-tauri/Cargo.toml) — there is **no HTTP client crate** (`reqwest`, `hyper`, etc.) and **no keychain/credential reader** anywhere in the codebase.

---

## Technical Architecture

<p align="center">
  <img src="./assets/readme/architecture.svg" width="100%" alt="VibeBar three-stage technical architecture showing Tauri v2 desktop core, official CLI adapters, trust wall, and unmodified official CLIs">
</p>

1. **Tauri v2 Desktop Core (`src-tauri/src/lib.rs`, `refresh_policy.rs`, `alerts.rs`, `storage.rs`)**
   Manages the native system tray, multi-monitor DPI popover positioning, non-focus-stealing low-quota floating toast window, `sys-locale` i18n, `Condvar`-driven low-frequency scheduler (defaults to **human-like random jitter with adaptive idle/error gradient backoff**, plus optional fixed intervals or 0-wakeup manual mode), single-flight per-provider refresh locks, 10s/60s cooldown debounce, and atomic local caches.
2. **Offline Local Token Scanner (`src-tauri/src/token_usage.rs`, `codex_quota.rs`, `claude_quota.rs`)**
   Reads local SQLite protobufs, JSON, and JSONL logs directly from disk — zero network traffic, zero credentials, millisecond scan speed.
3. **Zero-OAuth Official CLI Adapters (`pty_quota.rs`, `codex_quota.rs`, `claude_quota.rs`)**
   Drives each unmodified official binary through its native local interface (PTY/VT100, stdio JSON-RPC, or JSON stdout) with strict timeouts and RAII process-group cleanup.
4. **Zero-OAuth Trust Boundary**
   All authentication, Keychain access, OAuth refresh, User-Agent, TLS fingerprint, and backend RPCs remain **100% inside each official CLI binary**.

---

## Quick Start

### Download Prebuilt Releases

Prebuilt installers are built automatically via GitHub Actions for every tagged release (`v*`):
- **macOS**: Apple Silicon (`aarch64`) `.dmg` &amp; Intel (`x86_64`) `.dmg`
- **Windows**: Intel/AMD (`x64`) &amp; ARM64 (`aarch64`) `.msi` / `-setup.exe`

Check the [Releases](https://github.com/NanmiCoder/VibeBar/releases) page.

### Build from Source

**Prerequisites:** At least one official CLI installed &amp; signed in (`agy`, `codex`, or `claude`), plus [Rust](https://rustup.rs) (`1.80+`). On Linux, install `libwebkit2gtk-4.1-dev` and `libappindicator3-dev`.

```bash
git clone https://github.com/NanmiCoder/VibeBar.git
cd VibeBar/src-tauri

# Run all Rust unit tests
cargo test

# Launch desktop tray app
cargo run
```

```bash
# macOS: build local VibeBar.app bundle (no tauri-cli needed)
./scripts/build-macos-app.sh
open ./dist/VibeBar.app

# Cross-platform installers (.dmg / .msi / .AppImage / .deb)
cargo install tauri-cli --version "^2"
cargo tauri build
```

---

## Safety Guardrails

| Setting / Invariant | Default | Why |
|---|---|---|
| **Refresh mode** | Random · Balanced (`20–40m` base) | Irregular seconds + adaptive idle/error gradient backoff (`1.0×` → `1.35×` → `1.8×` → `2.4×`, capped at `150m`) + wake jitter (`15–75s`) |
| **Alternative modes** | Random (`Active 12–24m` / `Relaxed 40–70m`), Fixed (`15m` / `30m` / `60m`), or Manual (`0` wakeups) | Wall-clock `Condvar` scheduler — never high-frequency polling |
| **Cooldown debounce** | `10s` manual / `60s` auto | Prevents accidental double-click storms |
| **Token analytics** | 100% local read-only | Scans `~/.gemini/`, `~/.codex/` (or `CODEX_HOME`), and `~/.claude/` (or `CLAUDE_CONFIG_DIR`) locally with zero network requests |
| **Credential access** | None | Never touches Keychain, Secret Service, or OAuth files |
| **Local state** | `~/.config/vibebar/` | Stores only `settings.json` and per-provider quota caches (`last-quota.json`, `last-quota-codex.json`, `last-quota-claude.json` — no tokens; auto-migrates from legacy `~/.config/agy-usage/`) |

---

## License

[MIT](./LICENSE)
