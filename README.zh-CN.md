<p align="center">
  <img src="./assets/readme/preview.zh-CN.png" width="100%" alt="VibeBar 浅色 Bento 桌面端界面：左侧官方品牌 CLI 侧栏、180° 分段朱红额度表盘、带每日缓存命中率的柱状图悬浮卡、官方模型额度池与模型消耗排行">
</p>

<h1 align="center">VibeBar</h1>

<p align="center">
  <strong>轻量级跨平台多 CLI 额度、本地 Token 消耗与缓存命中率托盘监控器 —— 统一支持 Google Antigravity、OpenAI Codex 与 Anthropic Claude Code，严格通过原版官方 CLI 与纯本地日志扫描实现，零封号风险。</strong>
</p>

<p align="center">
  <a href="./README.md">English</a> · <strong>简体中文</strong>
</p>

<p align="center">
  <a href="#核心特性">核心特性</a> ·
  <a href="#当前各平台查询方式">查询方式</a> ·
  <a href="#前置准备安装并登录官方-cli">CLI 安装与登录</a> ·
  <a href="#为什么零-oauth-更安全">安全对比</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#防风控护栏">安全护栏</a>
</p>

---

## 核心特性

- **原生 Rust + Tauri v2**：零 `node_modules`、零前端打包器、约 9 MB 轻量体积，配合跨午夜校验的本地磁盘缓存实现秒开即显。
- **统一官方品牌侧边栏**：左侧独立侧栏集中管理 **Google Antigravity (`agy`)**、**OpenAI Codex (`codex`)** 与 **Anthropic Claude Code (`claude`)**，内置本地品牌图标、每周优先余量进度条、自动探测已安装 CLI 与一键并发刷新。
- **Swiss Alabaster 浅色 Bento 仪表盘**：
  - **周额度优先核心表盘**：180° 朱红分段刻度圆弧，支持数字滚动动效与 **周 / 5H** 弹性滑块切换，附带订阅等级徽章、重置倒计时与可点击跳转的黑曜石**模型额度池**卡片。
  - **纯离线 Token 与缓存命中率分析**：只读扫描本机 **Antigravity**、**Gemini CLI**、**Codex** 与 **Claude Code** 日志，提供 **今日 / 7D / 30D** 45° 斜纹胶囊柱状图与均值参考线；**悬浮柱状图即可滑出黑曜石详情卡，实时查看每日缓存命中率、输入/输出拆解、对话轮数与单轮均耗**；「模型详情」排行同步展示每个模型的缓存命中率。
  - **低余额阈值预警弹窗**：同时覆盖每周与 5 小时窗口（支持 `20%` / `10%` / `5%` 多档阈值），窗口展开时应用内提醒，收起至托盘时自动弹出不抢焦点的桌面悬浮窗（分平台去重，恢复后自动重武装）。
- **开箱即用的桌面细节与双语适配**：通过 `sys-locale` 自动跟随系统语言（中文原生 **亿 / 万** 单位，英文 `B / M / K`）、点击邮箱胶囊一键切换隐私遮罩、紧贴托盘图标的多屏 DPI 自适应定位（拔插外接屏自动重锚定）与 macOS 顶栏余量显示。

---

## 当前各平台查询方式

VibeBar 本体**不发起任何 HTTP 请求**，也**不读取系统钥匙串或任何 OAuth 凭证文件**。实时额度严格通过**本机原版官方 CLI**获取，Token 消耗与缓存命中率则完全通过**只读扫描本地日志**完成：

| 平台 | 官方 CLI | 实时额度查询方式（零 OAuth） | 本地 Token 统计来源（纯离线只读） |
|---|---|---|---|
| **Google Antigravity** | `agy` | 通过 `portable-pty` + `vt100`（`55×180`）在独立空沙箱目录中拉起原版 `agy`，执行 `/usage`（并附加仅本次会话生效的官方 `statusLine` 获取订阅等级），解析终端渲染画面后通过 RAII `ChildGuard` 立即清理退出。 | `~/.gemini/antigravity/conversations/*.db`（原生 Protobuf `gen_metadata`）+ `transcript.jsonl`，以及 Gemini CLI `~/.gemini/tmp/*/chats/session-*.json` |
| **OpenAI Codex** | `codex` | 拉起官方 `codex app-server --stdio`，通过本地标准输入输出管道发送标准 JSON-RPC 请求（`initialize`、`account/read`、`account/rateLimits/read`）获取账号与限额窗口。 | `~/.codex/sessions/` 与 `~/.codex/archived_sessions/`（自动兼容 `CODEX_HOME` 环境变量） |
| **Anthropic Claude Code** | `claude` | 调用官方 `claude auth status` 与 `claude -p "/usage" --output-format json --no-session-persistence --strict-mcp-config --setting-sources ""`（绝不传 `--bare`，保持官方登录态）。 | `~/.claude/projects/**/*.jsonl`（含嵌套子代理日志，按全局 `message.id` 精确去重，自动兼容 `CLAUDE_CONFIG_DIR` 环境变量） |

> **缓存命中率口径说明**：四个本地日志解析器已统一将未命中输入（含缓存写入）归一化为 `input_tokens`，将缓存读取归一化为 `cached_input_tokens`，按行业标准公式精确计算每日与分模型缓存命中率：`cached_input_tokens / (input_tokens + cached_input_tokens) × 100%`。

> **API Key / 云厂商模式说明**：若你的 `codex` 或 `claude` 使用 API Key（或 Bedrock / Vertex / Foundry）而非订阅账号登录，VibeBar 会自动切换为 **API Key 模式**，同时保持完整的**本地离线 Token 与缓存命中率统计**正常运行。

---

## 前置准备：安装并登录官方 CLI

> [!IMPORTANT]
> 由于 VibeBar 采用 **100% 零 OAuth 架构**，应用不会内置登录流程，而是直接调用本机已安装并登录好的官方 CLI。**你不需要把三款 CLI 全部装齐**——只安装日常使用的平台即可，VibeBar 会自动识别。

### 1. Google Antigravity (`agy`)
- **安装**：前往 [antigravity.google](https://antigravity.google) 下载并安装官方 Antigravity CLI（`agy`）。
- **登录**：在终端运行 `agy` 完成官方 Google 账号登录。
- **验证**：在 `agy` 中输入 `/usage`，确认额度面板正常显示。

### 2. OpenAI Codex (`codex`)
```bash
npm i -g @openai/codex
codex login
```
在终端运行 `codex --version` 确认可用（ChatGPT Plus / Pro / Team / Enterprise 订阅展示实时限额窗口，API Key 模式仍可查看本地 Token 统计）。

### 3. Anthropic Claude Code (`claude`)
```bash
npm i -g @anthropic-ai/claude-code
claude auth login
```
在终端运行 `claude auth status`，确认输出包含 `"loggedIn": true`。

> **自定义路径提示**：VibeBar 自动检索系统 `PATH` 及常见的 `nvm`、`fnm`、Homebrew、npm 全局目录；若安装在自定义位置，可在 **设置 → CLI 路径** 中手动指定。

---

## 为什么零 OAuth 更安全？

<p align="center">
  <img src="./assets/readme/comparison.zh-CN.svg" width="100%" alt="第三方 OAuth 直连查额度工具与 VibeBar 官方 CLI 方案的风控对比图">
</p>

许多第三方额度监控工具会读取系统钥匙串或本地目录中的个人 OAuth 凭证，并在代码中嵌入官方 `client_id` / `client_secret` 直接高频轮询厂商内部接口——这存在极高的封号与违反服务条款风险。

**VibeBar 采用完全可审计的合规方案**：打开 [`src-tauri/Cargo.toml`](./src-tauri/Cargo.toml) 即可验证，整个项目**没有任何 HTTP 网络库**（无 `reqwest` / `hyper`），也**没有任何系统钥匙串或 OAuth 文件读取代码**。

---

## 技术原理架构

<p align="center">
  <img src="./assets/readme/architecture.zh-CN.svg" width="100%" alt="VibeBar 三段式技术原理架构图：Tauri v2 桌面核心与离线缓存命中扫描器、多平台官方 CLI 适配器、零 OAuth 信任边界与原版官方 CLI">
</p>

1. **Tauri v2 桌面核心（`lib.rs`、`refresh_policy.rs`、`alerts.rs`、`storage.rs`）**
   负责系统托盘、紧贴托盘的多屏 DPI 浮窗定位、不抢焦点的低余额悬浮提醒窗口、`sys-locale` 自动中英双语、基于 `Condvar` 的低频调度器（默认**智能随机梯度刷新**，支持固定周期与零唤醒手动模式）、分平台单飞锁、冷却防抖与原子化本地缓存。
2. **纯离线本地 Token 与缓存命中扫描器（`token_usage.rs`、`codex_quota.rs`、`claude_quota.rs`）**
   直接以只读方式解析本地 SQLite Protobuf、JSON 与 JSONL 会话日志，毫秒级汇总最近 30 天每日与分模型的消耗、轮数及缓存命中率，全程零网络通信。
3. **零 OAuth 官方 CLI 适配器（`pty_quota.rs`、`codex_quota.rs`、`claude_quota.rs`）**
   分别通过跨平台 PTY/VT100、stdio JSON-RPC 与官方 JSON 输出驱动原版 CLI，具备严格超时与 RAII 进程组清理保护。
4. **零 OAuth 信任边界（Trust Wall）**
   所有钥匙串读取、OAuth 刷新、User-Agent、TLS 指纹与后端通信 **100% 由各官方原版 CLI 独立完成**。

---

## 快速开始

### 直接下载发行版

每次推送版本标签（`v*`）时，GitHub Actions 自动构建全架构安装包：
- **macOS**：Apple Silicon（`aarch64`）`.dmg` 与 Intel（`x86_64`）`.dmg`
- **Windows**：Intel/AMD（`x64`）与 ARM64（`aarch64`）`.msi` / `-setup.exe`

前往 [Releases](https://github.com/NanmiCoder/VibeBar/releases) 页面下载。

### 从源码构建

**环境要求**：至少已安装并登录一款官方 CLI（`agy`、`codex` 或 `claude`），已安装 [Rust](https://rustup.rs)（`1.80+`）。Linux 需安装 `libwebkit2gtk-4.1-dev` 与 `libappindicator3-dev`。

```bash
git clone https://github.com/NanmiCoder/VibeBar.git
cd VibeBar/src-tauri

# 运行全部单元测试
cargo test

# 启动桌面托盘程序
cargo run
```

```bash
# macOS：一键构建并安装本地 VibeBar.app（无需安装 tauri-cli）
./scripts/build-macos-app.sh
cp -R ./dist/VibeBar.app /Applications/VibeBar.app
open /Applications/VibeBar.app

# 构建跨平台安装包（.dmg / .msi / .AppImage / .deb）
cargo install tauri-cli --version "^2"
cargo tauri build
```

---

## 防风控护栏

| 机制 / 默认值 | 说明 |
|---|---|
| **默认智能随机刷新（均衡 20–40m）** | 采用三角分布秒级抖动，避免机械整点轮询；额度无变化或异常时按梯度自动放缓（`1.0×` → `1.35×` → `1.8×` → `2.4×`，上限 `150m`），休眠唤醒附带 `15–75s` 自然延迟 |
| **多档策略自由切换** | 支持随机三档（`活跃 12–24m` / `均衡 20–40m` / `舒缓 40–70m`）、固定周期（`15m` / `30m` / `60m`）以及纯手动（`0` 后台唤醒） |
| **冷却防抖保护** | 手动 10s / 自动 60s 冷却窗口，防止误触连点 |
| **纯本地 Token 与缓存统计** | 只读扫描本机 `~/.gemini/`、`~/.codex/`（或 `CODEX_HOME`）与 `~/.claude/`（或 `CLAUDE_CONFIG_DIR`）日志与 SQLite，零联网请求 |
| **零凭证接触** | 绝不读取钥匙串、Secret Service 或任何 OAuth 凭证文件 |
| **本地配置目录** | `~/.config/vibebar/` 仅保存 `settings.json`、分平台额度缓存与按本地日期校验的离线 Token 缓存 JSON（不含任何凭证；自动兼容迁移旧版 `~/.config/agy-usage/` 配置） |

---

## 开源协议

[MIT](./LICENSE)
