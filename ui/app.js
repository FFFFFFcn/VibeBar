(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const PROVIDERS = ["antigravity", "codex", "claude"];

  const PROVIDER_META = {
    antigravity: {
      id: "antigravity",
      name: "Antigravity",
      shortName: "Agy",
      cliName: "agy",
      engineBadge: "Official agy CLI",
      poolsBadge: "Local PTY",
      logHint: "~/.gemini",
      installCmd: null,
      customPathKey: "custom_agy_path",
      inputId: "opt-agy-path",
      dotId: "cli-dot-agy",
      statusId: "cli-status-agy",
    },
    codex: {
      id: "codex",
      name: "Codex",
      shortName: "Codex",
      cliName: "codex",
      engineBadge: "Codex app-server",
      poolsBadge: "JSON-RPC",
      logHint: "~/.codex/sessions",
      installCmd: "npm i -g @openai/codex",
      customPathKey: "custom_codex_path",
      inputId: "opt-codex-path",
      dotId: "cli-dot-codex",
      statusId: "cli-status-codex",
    },
    claude: {
      id: "claude",
      name: "Claude Code",
      shortName: "Claude",
      cliName: "claude",
      engineBadge: "Official claude CLI",
      poolsBadge: "Official CLI",
      logHint: "~/.claude/projects",
      installCmd: "npm i -g @anthropic-ai/claude-code",
      customPathKey: "custom_claude_path",
      inputId: "opt-claude-path",
      dotId: "cli-dot-claude",
      statusId: "cli-status-claude",
    },
  };

  const I18N = {
    en: {
      htmlLang: "en",
      navOverview: "Overview",
      navModels: "Models",
      navSettings: "Settings",
      pageTitle: "Your Usage",
      githubTitle: "GitHub · NanmiCoder/agy-usage",
      pinTitle: "Pin on top",
      maskTitle: "Privacy mask: hide or show account email",
      refreshTitle: (cli) => `Refresh ${cli} quota & rescan local logs`,
      refreshAllLabel: "Refresh All",
      refreshAllTitle: "Refresh all detected CLIs in parallel & rescan local logs",
      hideTitle: "Hide to tray",
      accountUnchecked: "Not checked",
      planTooltip: (cli, raw) => `Subscription tier (${cli}): ${raw}`,
      kpiFiveHour: {
        antigravity: "5-Hour Window",
        codex: "5-Hour Limit",
        claude: "Session (5H)",
      },
      kpiWeekly: "Weekly Pool",
      kpiTokens: (rangeLabel) => `Tokens (${rangeLabel})`,
      kpiHealthy: "OK",
      kpiLow: "Low",
      kpiOffline: "Offline",
      gaugeTitle: "Quota Health",
      gauge5h: "5H",
      gaugeWk: "Wk",
      gauge7d: "7D",
      gaugeLeft: "left",
      resetsIn: (t) => `Resets in ${t}`,
      quotaAvailable: "Quota available · healthy",
      emptyGaugeDesc: (cli) =>
        `Runs your unmodified local ${cli} CLI. Zero OAuth reads, zero direct API calls.`,
      apiKeyTitle: "API Key Mode",
      apiKeyDesc:
        "No subscription quota window — offline local token analytics remain active.",
      recheckBtn: "Re-check",
      cliNotFoundTitle: (name) => `${name} CLI not found`,
      cliNotFoundAgy:
        "Install Antigravity CLI (agy) or configure its binary path in Settings.",
      cliNotFoundInstall: (name) =>
        `Install the official ${name} CLI or specify a custom binary path in Settings.`,
      openSettingsBtn: "Open Settings",
      checkQuotaBtn: "Check Quota Now",
      checkingBtn: (cli) => `Querying ${cli}…`,
      obsidianTitle: "Model\nPools",
      obsidianPoolsCount: (n) => (n === 1 ? "1 pool" : `${n} pools`),
      obsidianZeroOauth: "0 OAuth",
      obsidianApiKey: "API Key",
      obsidianNotInstalled: "Not installed",
      obsidianRefreshTitle: "Refresh active CLI quota",
      obsidianDetailTitle: "Inspect all model pools",
      analyticsTitle: "Token Analytics",
      scopeCurrent: "Current",
      scopeAll: "All",
      rangeToday: "Today",
      range7d: "7D",
      range30d: "30D",
      srcAll: "All",
      srcAgy: "Antigravity",
      srcGemini: "Gemini",
      srcGeminiFull: "Gemini CLI",
      srcCodex: "Codex",
      srcClaude: "Claude",
      srcClaudeFull: "Claude Code",
      sessionsCount: (n) => (n === 1 ? "1 session" : `${n} sessions`),
      chartMetricTotal: "Local Tokens",
      chartMetricBreakdown: "Today Breakdown",
      turnsCount: (n) => `${n} turns`,
      avgPrefix: (v) => `avg ${v}`,
      tokInput: "Input",
      tokOutput: "Output",
      tokReason: "Think",
      tokCache: "Cache",
      tokensScanning: "Scanning local CLI logs offline…",
      tokensEmpty: "No local token records in this window yet.",
      poolsCardTitle: "Official Quota Pools",
      leaderboardTitle: "Top Models",
      leaderboardBadge: (range, scope) => `${range} · ${scope} · Offline`,
      leaderboardAllScope: "All CLIs",
      fiveHourLabel: "5-Hour Rolling",
      weeklyLabel: "Weekly Limit",
      usedPrefix: (pct) => `Used ${pct}%`,
      modelsCount: (n) => (n === 1 ? "1 model" : `${n} models`),
      settingsLanguage: "Language",
      settingsLanguageAuto: "Follows OS",
      settingsLanguageManual: "Manual",
      langAuto: "System",
      settingsRefresh: "Auto-Refresh Policy",
      settingsRefreshBadge: "Safest: Manual",
      intervalManual: "Manual",
      helpRefreshHtml:
        "Manual mode keeps 0 background wakeups. Optional intervals refresh detected official CLIs (<code>agy</code>, <code>codex</code>, <code>claude</code>) at low frequency.",
      settingsTrayProvider: "Menu Bar Provider",
      trayProviderActive: "Active",
      trayProviderFollows: "Follows Active",
      trustTitle: "Zero-OAuth Compliance Guarantee",
      trustDesc:
        "All 3 official CLIs (agy, codex, claude) run locally with zero credential reading and zero HTTP calls from this app. Token analytics reads local logs offline.",
      settingsDisplay: "Display & CLI Paths",
      trayTitleLabel: "Menu bar percentage",
      trayTitleSub: "macOS top menu bar only",
      maskAccountLabel: "Privacy mode (mask email)",
      maskAccountSub: "Hide account address for screenshots & demos",
      cliPathsTitle: "Custom CLI binary paths",
      cliPathPlaceholder: (cli) => `Auto-detect (${cli})`,
      cliNotDetected: "Not detected",
      saveBtn: "Save",
      backBtn: "Back",
      quitBtn: "Quit App",
      statusRefreshing: (cli) => `Querying official ${cli} CLI…`,
      statusRefreshingAll: "Refreshing detected CLIs…",
      statusScanning: "Scanning local logs offline…",
      statusCooldown: (s) => `Cooldown active — wait ${s}s`,
      statusManual: "Manual mode · 0 background polls · Offline token scanner",
      statusAuto: (m) => `Low-freq auto-refresh every ${m}m · Offline token scanner`,
      updatedPrefix: (rel) => `Updated ${rel}`,
      notChecked: "Not checked",
      justNow: "just now",
      secsAgo: (n) => `${n}s ago`,
      minsAgo: (n) => `${n}m ago`,
      hoursAgo: (n) => `${n}h ago`,
      daysAgo: (n) => `${n}d ago`,
      weekdays: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
      saveFailed: (e) => `Failed to save settings: ${e}`,
      refreshFailed: (e) => `Refresh failed: ${e}`,
    },
    zh: {
      htmlLang: "zh-CN",
      navOverview: "概览",
      navModels: "模型详情",
      navSettings: "设置",
      pageTitle: "用量与额度",
      githubTitle: "打开 GitHub 仓库 (NanmiCoder/agy-usage)",
      pinTitle: "置顶悬浮",
      maskTitle: "隐私遮罩：隐藏或显示账号邮箱",
      refreshTitle: (cli) => `刷新 ${cli} 官方额度并重新扫描本地日志`,
      refreshAllLabel: "全部刷新",
      refreshAllTitle: "并行刷新所有已安装的官方 CLI 并重扫本地日志",
      hideTitle: "收起到托盘",
      accountUnchecked: "未查询账号",
      planTooltip: (cli, raw) => `当前订阅套餐（${cli}）：${raw}`,
      kpiFiveHour: {
        antigravity: "5小时额度",
        codex: "5小时限额",
        claude: "当前会话",
      },
      kpiWeekly: "每周总额度",
      kpiTokens: (rangeLabel) => `${rangeLabel} 消耗`,
      kpiHealthy: "充足",
      kpiLow: "偏低",
      kpiOffline: "纯离线",
      gaugeTitle: "核心额度",
      gauge5h: "5H",
      gaugeWk: "周",
      gauge7d: "7天",
      gaugeLeft: "剩余",
      resetsIn: (t) => `${t} 后重置`,
      quotaAvailable: "额度充足 · 状态健康",
      emptyGaugeDesc: (cli) =>
        `仅调用本机原版 ${cli} CLI。零 OAuth 读取，零直接发起网络请求。`,
      apiKeyTitle: "API Key 模式",
      apiKeyDesc:
        "无订阅额度窗口；下方本地离线 Token 统计继续正常运行。",
      recheckBtn: "重新检查",
      cliNotFoundTitle: (name) => `未检测到 ${name} CLI`,
      cliNotFoundAgy:
        "请安装官方 Antigravity CLI（agy）或在设置中指定路径。",
      cliNotFoundInstall: (name) =>
        `请先安装官方 ${name} CLI，或在设置中手动指定路径。`,
      openSettingsBtn: "前往设置",
      checkQuotaBtn: "立即查询额度",
      checkingBtn: (cli) => `正在查询 ${cli}…`,
      obsidianTitle: "模型额度池",
      obsidianPoolsCount: (n) => `${n} 个池`,
      obsidianZeroOauth: "0 OAuth",
      obsidianApiKey: "API Key",
      obsidianNotInstalled: "未安装",
      obsidianRefreshTitle: "立即刷新当前 CLI 额度",
      obsidianDetailTitle: "查看全部模型明细",
      analyticsTitle: "Token 消耗趋势",
      scopeCurrent: "当前",
      scopeAll: "全部",
      rangeToday: "今日",
      range7d: "7D",
      range30d: "30D",
      srcAll: "全部",
      srcAgy: "Antigravity",
      srcGemini: "Gemini",
      srcGeminiFull: "Gemini CLI",
      srcCodex: "Codex",
      srcClaude: "Claude",
      srcClaudeFull: "Claude Code",
      sessionsCount: (n) => `${n} 个会话`,
      chartMetricTotal: "本地消耗",
      chartMetricBreakdown: "今日构成",
      turnsCount: (n) => `${n} 轮对话`,
      avgPrefix: (v) => `均 ${v}`,
      tokInput: "输入",
      tokOutput: "输出",
      tokReason: "思考",
      tokCache: "缓存",
      tokensScanning: "正在纯离线扫描本地 CLI 日志…",
      tokensEmpty: "当前时间范围暂无本地 Token 消耗记录。",
      poolsCardTitle: "官方模型额度池",
      leaderboardTitle: "模型消耗排行",
      leaderboardBadge: (range, scope) => `${range} · ${scope} · 纯离线`,
      leaderboardAllScope: "全部 CLI",
      fiveHourLabel: "5 小时滚动额度",
      weeklyLabel: "每周总额度",
      usedPrefix: (pct) => `已用 ${pct}%`,
      modelsCount: (n) => `${n} 个模型`,
      settingsLanguage: "界面语言",
      settingsLanguageAuto: "跟随系统",
      settingsLanguageManual: "手动指定",
      langAuto: "跟随系统",
      settingsRefresh: "自动刷新策略",
      settingsRefreshBadge: "最安全：手动",
      intervalManual: "手动",
      helpRefreshHtml:
        "手动模式零后台唤醒；可选低频自动刷新已安装的官方 CLI（<code>agy</code>、<code>codex</code>、<code>claude</code>）。",
      settingsTrayProvider: "状态栏显示来源",
      trayProviderActive: "当前",
      trayProviderFollows: "跟随当前",
      trustTitle: "零封号风险 · 合规架构保障",
      trustDesc:
        "全部 3 款官方 CLI（agy、codex、claude）均在本地直接运行，本应用零凭据读取、零发起 HTTP 请求；Token 统计纯离线扫描本地日志。",
      settingsDisplay: "显示与 CLI 路径",
      trayTitleLabel: "顶部状态栏显示剩余百分比",
      trayTitleSub: "仅 macOS 顶部菜单栏生效",
      maskAccountLabel: "隐私模式（遮罩邮箱）",
      maskAccountSub: "截图或录屏时自动隐藏真实邮箱",
      cliPathsTitle: "自定义 CLI 可执行文件路径",
      cliPathPlaceholder: (cli) => `留空自动探测 (${cli})`,
      cliNotDetected: "未检测到",
      saveBtn: "保存",
      backBtn: "返回",
      quitBtn: "退出程序",
      statusRefreshing: (cli) => `正在调用官方 ${cli} CLI…`,
      statusRefreshingAll: "正在并行刷新已安装的 CLI…",
      statusScanning: "正在纯离线扫描本地日志…",
      statusCooldown: (s) => `冷却保护中，请 ${s}s 后重试`,
      statusManual: "手动模式 · 零后台轮询 · 本地离线 Token 统计",
      statusAuto: (m) => `低频自动刷新（每 ${m} 分钟）· 本地离线统计`,
      updatedPrefix: (rel) => `更新于 ${rel}`,
      notChecked: "尚未查询",
      justNow: "刚刚",
      secsAgo: (n) => `${n}s 前`,
      minsAgo: (n) => `${n}m 前`,
      hoursAgo: (n) => `${n}h 前`,
      daysAgo: (n) => `${n}d 前`,
      weekdays: ["周日", "周一", "周二", "周三", "周四", "周五", "周六"],
      saveFailed: (e) => `保存设置失败: ${e}`,
      refreshFailed: (e) => `刷新失败: ${e}`,
    },
  };

  const state = {
    view: null,
    activeView: "overview", // "overview" | "models" | "settings"
    gaugeWindow: "5h", // "5h" | "weekly"
    tokenScope: "current", // "current" | "all"
    tokenRange: "last_7d", // "today" | "last_7d" | "last_30d"
    tokenSource: "all", // "all" | "antigravity" | "gemini" | "codex" | "claude"
    selectedBarIdx: null,
    currentSeries: [],
    tokenReport: null,
    tokenScanning: false,
    showTokenLoading: false,
    tokenError: null,
    uiError: null,
    tokenScanSeq: 0,
    providerSwitchSeq: 0,
    pendingProviderTarget: null,
    lastTokenScopeKey: "",
    pinned: false,
    lang: "en",
    lastQuotaKey: "",
    saveQueue: Promise.resolve(),
  };

  const $ = (id) => document.getElementById(id);

  function t() {
    return I18N[state.lang] || I18N.en;
  }

  function escapeHtml(text) {
    return String(text ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function clampPct(v) {
    return Math.max(0, Math.min(100, Number(v) || 0));
  }

  function formatCompactPct(v) {
    const n = clampPct(v);
    if (n === 100 || n === 0) return `${n.toFixed(0)}%`;
    return `${n.toFixed(1)}%`;
  }

  function trimTrailingZero(str) {
    return str.replace(/\.0+$/, "").replace(/(\.\d*[1-9])0+$/, "$1");
  }

  function formatTokens(n) {
    const num = Number(n) || 0;
    if (state.lang === "zh") {
      if (num >= 1e8) {
        const yi = num / 1e8;
        if (yi >= 100) return `${trimTrailingZero(yi.toFixed(1))}亿`;
        if (yi >= 10) return `${yi.toFixed(1)}亿`;
        return `${yi.toFixed(2)}亿`;
      }
      if (num >= 1e4) {
        const wan = num / 1e4;
        if (wan >= 100) return `${Math.round(wan)}万`;
        return `${trimTrailingZero(wan.toFixed(1))}万`;
      }
      return String(Math.round(num));
    }

    if (num >= 1e9) return `${(num / 1e9).toFixed(2)}B`;
    if (num >= 1e6) return `${(num / 1e6).toFixed(num >= 1e8 ? 1 : 2)}M`;
    if (num >= 1e3) return `${(num / 1e3).toFixed(num >= 1e5 ? 0 : 1)}K`;
    return String(Math.round(num));
  }

  function formatAxisTokens(n) {
    const num = Number(n) || 0;
    if (num === 0) return "0";
    if (state.lang === "zh") {
      if (num >= 1e8) {
        const yi = num / 1e8;
        return `${trimTrailingZero(yi >= 10 ? yi.toFixed(0) : yi.toFixed(1))}亿`;
      }
      if (num >= 1e4) {
        const wan = num / 1e4;
        return `${trimTrailingZero(wan >= 10 ? wan.toFixed(0) : wan.toFixed(1))}万`;
      }
      return String(Math.round(num));
    }

    if (num >= 1e9) return `${(num / 1e9).toFixed(num % 1e9 === 0 ? 0 : 1)}B`;
    if (num >= 1e6) return `${(num / 1e6).toFixed(num >= 1e7 ? 0 : 1)}M`;
    if (num >= 1e3) return `${Math.round(num / 1e3)}K`;
    return String(Math.round(num));
  }

  function measurePillTextWidth(text) {
    let w = 0;
    for (const ch of String(text)) {
      w += ch.charCodeAt(0) > 255 ? 10.2 : 6.2;
    }
    return w;
  }

  function maskEmail(email) {
    if (!email) return "";
    const parts = email.split("@");
    if (parts.length !== 2) return "***";
    const local = parts[0];
    const shown = local.length <= 2 ? local.slice(0, 1) : local.slice(0, 2);
    return `${shown}***@${parts[1]}`;
  }

  function formatRelativeTime(iso) {
    const dict = t();
    if (!iso) return dict.notChecked;
    const ms = Date.parse(iso);
    if (Number.isNaN(ms)) return dict.notChecked;
    const diffSec = Math.max(0, Math.floor((Date.now() - ms) / 1000));
    if (diffSec < 12) return dict.justNow;
    if (diffSec < 60) return dict.secsAgo(diffSec);
    const diffMin = Math.floor(diffSec / 60);
    if (diffMin < 60) return dict.minsAgo(diffMin);
    const diffHr = Math.floor(diffMin / 60);
    if (diffHr < 24) return dict.hoursAgo(diffHr);
    return dict.daysAgo(Math.floor(diffHr / 24));
  }

  function formatWindowResetText(win) {
    const dict = t();
    const resetsIn = String(win?.resets_in || "").trim();
    if (resetsIn) return dict.resetsIn(resetsIn);
    const statusText = String(win?.status_text || "").trim();
    if (statusText) return statusText;
    return dict.quotaAvailable;
  }

  function getRangeLabel(rangeKey) {
    const dict = t();
    if (rangeKey === "today") return dict.rangeToday;
    if (rangeKey === "last_30d") return dict.range30d;
    return dict.range7d;
  }

  function resolveLanguage(view) {
    if (view?.resolved_language === "zh" || view?.resolved_language === "en") {
      return view.resolved_language;
    }
    const nav = (navigator.language || "en").toLowerCase();
    return nav.startsWith("zh") ? "zh" : "en";
  }

  function getActiveProvider(view = state.view) {
    const raw =
      view?.active_provider || view?.settings?.active_provider || "antigravity";
    return PROVIDERS.includes(raw) ? raw : "antigravity";
  }

  function getProviderMeta(providerId) {
    return PROVIDER_META[providerId] || PROVIDER_META.antigravity;
  }

  function getProviderState(view, providerId) {
    const pid = PROVIDERS.includes(providerId) ? providerId : "antigravity";
    const mapped = view?.providers?.[pid];
    if (mapped) {
      return mapped;
    }
    if (pid === getActiveProvider(view)) {
      return {
        provider: pid,
        snapshot: view?.snapshot || null,
        refreshing: !!view?.refreshing,
        last_error: view?.last_error || null,
        cooldown_remaining_secs: view?.cooldown_remaining_secs ?? null,
        detected_path:
          pid === "antigravity" ? view?.agy_detected_path || null : null,
      };
    }
    return {
      provider: pid,
      snapshot: null,
      refreshing: false,
      last_error: null,
      cooldown_remaining_secs: null,
      detected_path: null,
    };
  }

  function getActiveProviderState(view = state.view) {
    return getProviderState(view, getActiveProvider(view));
  }

  function isAnyProviderRefreshing(view = state.view) {
    if (!view) return false;
    if (view.providers) {
      return PROVIDERS.some((pid) => !!view.providers[pid]?.refreshing);
    }
    return !!view.refreshing;
  }

  function isApiKeyMode(snap) {
    if (!snap) return false;
    const groups = snap.groups || [];
    if (groups.length > 0) return false;
    return /api\s*key|bedrock|vertex|foundry/i.test(String(snap.plan || ""));
  }

  function getPrimaryGroup(snapshot, providerId = getActiveProvider()) {
    if (!snapshot || !snapshot.groups || !snapshot.groups.length) return null;
    if (providerId === "antigravity") {
      return (
        snapshot.groups.find((g) =>
          (g.name || "").toLowerCase().includes("gemini")
        ) || snapshot.groups[0]
      );
    }
    if (providerId === "codex") {
      return (
        snapshot.groups.find((g) =>
          (g.name || "").toLowerCase().includes("codex")
        ) || snapshot.groups[0]
      );
    }
    if (providerId === "claude") {
      return (
        snapshot.groups.find((g) => {
          const n = (g.name || "").toLowerCase();
          return n.includes("all models") || n === "claude models" || n.includes("claude");
        }) || snapshot.groups[0]
      );
    }
    return snapshot.groups[0];
  }

  function getEffectiveGaugeWindow(primary) {
    if (!primary) return state.gaugeWindow;
    const has5h = !!primary.five_hour;
    const hasWk = !!primary.weekly;
    if (state.gaugeWindow === "5h" && !has5h && hasWk) return "weekly";
    if (state.gaugeWindow === "weekly" && !hasWk && has5h) return "5h";
    return state.gaugeWindow;
  }

  function getProviderBadgeSummary(pState) {
    const snap = pState?.snapshot;
    if (!snap) return null;
    if (isApiKeyMode(snap)) {
      return { text: "API", low: false };
    }
    const primary = getPrimaryGroup(snap, pState.provider);
    if (!primary) return null;
    const win = primary.five_hour || primary.weekly;
    if (!win) return null;
    const pct = clampPct(win.remaining_percent);
    return { text: `${Math.round(pct)}%`, low: pct <= 35 };
  }

  function getEffectiveTokenSource() {
    if (state.tokenScope === "all") {
      if (
        ["all", "antigravity", "gemini", "codex", "claude"].includes(
          state.tokenSource
        )
      ) {
        return state.tokenSource;
      }
      return "all";
    }
    const active = getActiveProvider();
    if (active === "antigravity") {
      return ["all", "antigravity", "gemini"].includes(state.tokenSource)
        ? state.tokenSource
        : "all";
    }
    return "all";
  }

  function getActiveRangeData() {
    if (!state.tokenReport) return null;
    return state.tokenReport[state.tokenRange] || state.tokenReport.last_7d || null;
  }

  function getSourceTotalsByKey(rangeData, key) {
    if (!rangeData) return null;
    if (key === "antigravity") return rangeData.antigravity || null;
    if (key === "gemini") return rangeData.gemini || null;
    if (key === "codex") return rangeData.codex || null;
    if (key === "claude") return rangeData.claude || null;
    return rangeData.totals || null;
  }

  function getSourceTotals(rangeData) {
    return getSourceTotalsByKey(rangeData, getEffectiveTokenSource());
  }

  function formatSourceShortTag(src) {
    const s = String(src || "").toLowerCase();
    if (s === "antigravity") return "Agy";
    if (s === "gemini") return "Gemini";
    if (s === "codex") return "Codex";
    if (s === "claude") return "Claude";
    return s || "";
  }

  function shortenPoolName(name, providerId) {
    const raw = String(name || "").trim();
    if (!raw) return getProviderMeta(providerId).name;
    return raw
      .replace(/\s+MODELS$/i, "")
      .replace(/^CLAUDE AND GPT$/i, "Claude & GPT")
      .replace(/^GEMINI$/i, "Gemini")
      .replace(/^CLAUDE$/i, "Claude")
      .replace(/^CODEX$/i, "Codex");
  }

  function applyStaticStrings() {
    const dict = t();
    const activeMeta = getProviderMeta(getActiveProvider());
    document.documentElement.lang = dict.htmlLang;

    $("nav-overview-label").textContent = dict.navOverview;
    $("nav-models-label").textContent = dict.navModels;
    $("nav-settings-label").textContent = dict.navSettings;
    $("hero-page-title").textContent = dict.pageTitle;

    $("btn-github").title = dict.githubTitle;
    $("btn-pin").title = dict.pinTitle;
    $("btn-mask").title = dict.maskTitle;
    $("btn-refresh").title = dict.refreshTitle(activeMeta.cliName);
    $("btn-hide").title = dict.hideTitle;

    $("refresh-all-label").textContent = dict.refreshAllLabel;
    $("btn-refresh-all").title = dict.refreshAllTitle;

    $("lbl-language").textContent = dict.settingsLanguage;
    $("btn-lang-auto").textContent = dict.langAuto;
    $("lbl-refresh").textContent = dict.settingsRefresh;
    $("badge-refresh").textContent = dict.settingsRefreshBadge;
    $("btn-int-manual").textContent = dict.intervalManual;
    $("help-refresh").innerHTML = dict.helpRefreshHtml;
    $("lbl-tray-provider").textContent = dict.settingsTrayProvider;
    $("btn-tp-active").textContent = dict.trayProviderActive;
    $("trust-title").textContent = dict.trustTitle;
    $("trust-desc").textContent = dict.trustDesc;

    $("lbl-display-section").textContent = dict.settingsDisplay;
    $("lbl-tray-title").textContent = dict.trayTitleLabel;
    $("sub-tray-title").textContent = dict.trayTitleSub;
    $("lbl-mask-account").textContent = dict.maskAccountLabel;
    $("sub-mask-account").textContent = dict.maskAccountSub;
    $("lbl-cli-paths").textContent = dict.cliPathsTitle;
    $("opt-agy-path").placeholder = dict.cliPathPlaceholder("agy");
    $("opt-codex-path").placeholder = dict.cliPathPlaceholder("codex");
    $("opt-claude-path").placeholder = dict.cliPathPlaceholder("claude");
    $("btn-save-paths").textContent = dict.saveBtn;
    $("btn-back").textContent = dict.backBtn;
    $("btn-quit").textContent = dict.quitBtn;
  }

  function renderProviderRibbon(view) {
    const active = getActiveProvider(view);
    const anyRefreshing = isAnyProviderRefreshing(view);

    PROVIDERS.forEach((pid) => {
      const btn = $(`prov-${pid}`);
      const dot = $(`prov-dot-${pid}`);
      const pctEl = $(`prov-pct-${pid}`);
      if (!btn || !dot || !pctEl) return;

      const pState = getProviderState(view, pid);
      const isActive = pid === active;
      const detected = !!pState.detected_path;
      const refreshing = !!pState.refreshing;

      btn.classList.toggle("active", isActive);
      btn.setAttribute("aria-selected", String(isActive));

      dot.className = "prov-dot";
      if (refreshing) {
        dot.classList.add("refreshing");
      } else if (detected) {
        dot.classList.add("detected");
      } else {
        dot.classList.add("missing");
      }

      const summary = getProviderBadgeSummary(pState);
      if (summary) {
        pctEl.textContent = summary.text;
        pctEl.classList.remove("hidden");
        pctEl.classList.toggle("low", summary.low);
      } else {
        pctEl.textContent = "";
        pctEl.classList.add("hidden");
        pctEl.classList.remove("low");
      }

      const meta = getProviderMeta(pid);
      btn.title = pState.detected_path
        ? `${meta.name} (${pState.detected_path})`
        : `${meta.name} · ${t().cliNotDetected}`;
    });

    const refreshAllBtn = $("btn-refresh-all");
    if (refreshAllBtn) {
      refreshAllBtn.classList.toggle("spinning", anyRefreshing);
    }
  }

  function formatPlanTier(rawPlan, providerId) {
    const raw = String(rawPlan || "").trim();
    if (!raw) return null;
    const lower = raw.toLowerCase();

    if (/api\s*key|bedrock|vertex|foundry/i.test(lower)) {
      return {
        label: /api\s*key/i.test(lower) ? "API Key" : raw,
        raw,
        tierClass: "tier-apikey",
        icon: `<svg viewBox="0 0 14 14" width="10" height="10" fill="none" aria-hidden="true"><circle cx="4.8" cy="7" r="2.2" stroke="currentColor" stroke-width="1.4"/><path d="M7 7h5.2M10.2 7v1.8M12 7v1.3" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>`,
      };
    }

    let label = raw
      .replace(/^google\s+ai\s+/i, "AI ")
      .replace(/^gemini\s+enterprise\b/i, "Enterprise")
      .trim();

    if (/ultra\s*(light|lite|5x)/i.test(lower)) {
      label = /5x/i.test(lower) ? "Ultra 5x" : "Ultra Light";
      return {
        label,
        raw,
        tierClass: "tier-ultra-light",
        icon: `<svg viewBox="0 0 14 14" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M7 1.2l1.45 3.65L12.1 6.3 8.45 7.75 7 11.4 5.55 7.75 1.9 6.3l3.65-1.45L7 1.2Z"/></svg>`,
      };
    }

    if (/ultra|\bmax\b/i.test(lower)) {
      if (/ultra/i.test(lower)) {
        label = /20x/i.test(lower) ? "Ultra 20x" : "AI Ultra";
      } else {
        label = raw;
      }
      return {
        label,
        raw,
        tierClass: "tier-ultra",
        icon: `<svg viewBox="0 0 14 14" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M7 1l1.6 3.9 3.9 1.6-3.9 1.6L7 12l-1.6-3.9L1.5 6.5l3.9-1.6L7 1Z"/></svg>`,
      };
    }

    if (/\bpro\b|\bplus\b/i.test(lower)) {
      if (providerId === "antigravity" && /\bpro\b/i.test(lower)) {
        label = "AI Pro";
      }
      return {
        label,
        raw,
        tierClass: "tier-pro",
        icon: `<svg viewBox="0 0 14 14" width="10" height="10" fill="currentColor" aria-hidden="true"><path d="M7 1.6L11.8 7 7 12.4 2.2 7 7 1.6Z"/></svg>`,
      };
    }

    if (/enterprise|team|business/i.test(lower)) {
      return {
        label,
        raw,
        tierClass: "tier-enterprise",
        icon: "",
      };
    }

    return {
      label,
      raw,
      tierClass: "tier-basic",
      icon: "",
    };
  }

  function renderHeroRibbon(view) {
    const dict = t();
    const activePid = getActiveProvider(view);
    const meta = getProviderMeta(activePid);
    const pState = getProviderState(view, activePid);
    const snap = pState?.snapshot;
    const primary = getPrimaryGroup(snap, activePid);
    const mask = !!view?.settings?.mask_account;

    const rawEmail = snap?.account || "";
    const shownEmail = rawEmail
      ? mask
        ? maskEmail(rawEmail)
        : rawEmail
      : dict.accountUnchecked;
    $("tag-account").textContent = shownEmail;

    const planEl = $("tag-plan");
    const planInfo = formatPlanTier(snap?.plan, activePid);
    if (planInfo) {
      planEl.className = `tag-pill tag-plan ${planInfo.tierClass}`;
      planEl.innerHTML = `${planInfo.icon}${escapeHtml(planInfo.label)}`;
      planEl.title = dict.planTooltip(meta.engineBadge, planInfo.raw);
    } else {
      planEl.className = "tag-pill tag-plan hidden";
      planEl.textContent = "";
      planEl.title = "";
    }

    const healthy = !pState?.last_error && !pState?.refreshing && !!pState?.detected_path;
    const engineEl = $("tag-engine");
    engineEl.innerHTML = `<span class="tag-dot ${healthy ? "healthy" : ""}"></span>${escapeHtml(meta.engineBadge)}`;
    engineEl.title = snap?.cli_version
      ? `${meta.engineBadge} · v${snap.cli_version}`
      : meta.engineBadge;

    // 3 inline KPIs on the right
    const fivePct = primary?.five_hour?.remaining_percent;
    const wkPct = primary?.weekly?.remaining_percent;
    const rangeData = getActiveRangeData();
    const totals = getSourceTotals(rangeData);

    const fiveVal = fivePct != null ? formatCompactPct(fivePct) : "--";
    const wkVal = wkPct != null ? formatCompactPct(wkPct) : "--";
    const tokVal = totals
      ? formatTokens(totals.total_tokens)
      : state.tokenScanning
        ? "…"
        : "--";

    const fiveBadge =
      fivePct != null
        ? `<span class="kpi-badge ${fivePct > 35 ? "ok" : ""}">${
            fivePct > 35 ? dict.kpiHealthy : dict.kpiLow
          }</span>`
        : "";

    const wkBadge =
      fivePct == null && wkPct != null
        ? `<span class="kpi-badge ${wkPct > 35 ? "ok" : ""}">${
            wkPct > 35 ? dict.kpiHealthy : dict.kpiLow
          }</span>`
        : "";

    const fiveHourLabel =
      (dict.kpiFiveHour && dict.kpiFiveHour[activePid]) || "5-Hour";

    $("inline-kpis").innerHTML = `
      <div class="kpi-item">
        <span class="kpi-icon" aria-hidden="true">
          <svg viewBox="0 0 16 16" width="14" height="14" fill="none">
            <path d="M8 2.2A5.8 5.8 0 1 1 2.2 8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
            <path d="M8 5v3.2l2.1 1.3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
        </span>
        <div class="kpi-meta">
          <div class="kpi-val-row">
            <span class="kpi-val">${escapeHtml(fiveVal)}</span>
            ${fiveBadge}
          </div>
          <span class="kpi-label">${escapeHtml(fiveHourLabel)}</span>
        </div>
      </div>

      <div class="kpi-item">
        <span class="kpi-icon" aria-hidden="true">
          <svg viewBox="0 0 16 16" width="14" height="14" fill="none">
            <rect x="2.5" y="3.2" width="11" height="10.2" rx="2.2" stroke="currentColor" stroke-width="1.5"/>
            <path d="M5.2 2v2.4M10.8 2v2.4M2.5 6.8h11" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
          </svg>
        </span>
        <div class="kpi-meta">
          <div class="kpi-val-row">
            <span class="kpi-val">${escapeHtml(wkVal)}</span>
            ${wkBadge}
          </div>
          <span class="kpi-label">${escapeHtml(dict.kpiWeekly)}</span>
        </div>
      </div>

      <div class="kpi-item">
        <span class="kpi-icon" aria-hidden="true">
          <svg viewBox="0 0 16 16" width="14" height="14" fill="none">
            <path d="M8.8 2L3.5 9h4.2l-.7 5 5.5-7H8.3l.5-5Z" stroke="currentColor" stroke-width="1.45" stroke-linejoin="round"/>
          </svg>
        </span>
        <div class="kpi-meta">
          <div class="kpi-val-row">
            <span class="kpi-val">${escapeHtml(tokVal)}</span>
            <span class="kpi-unit">${escapeHtml(dict.kpiOffline)}</span>
          </div>
          <span class="kpi-label">${escapeHtml(dict.kpiTokens(getRangeLabel(state.tokenRange)))}</span>
        </div>
      </div>
    `;
  }

  function buildSegmentedGaugeSvg(pct) {
    const totalTicks = 26;
    const filledTicks = Math.round((clampPct(pct) / 100) * totalTicks);
    const cx = 112;
    const cy = 108;
    const rInner = 74;
    const rOuter = 97;

    let ticksSvg = "";
    for (let i = 0; i < totalTicks; i++) {
      // Sweep from 180 deg (left) to 0 deg (right)
      const angleDeg = 180 - (i / (totalTicks - 1)) * 180;
      const rad = (angleDeg * Math.PI) / 180;
      const x1 = (cx + Math.cos(rad) * rInner).toFixed(2);
      const y1 = (cy - Math.sin(rad) * rInner).toFixed(2);
      const x2 = (cx + Math.cos(rad) * rOuter).toFixed(2);
      const y2 = (cy - Math.sin(rad) * rOuter).toFixed(2);
      const active = i < filledTicks;
      const stroke = active ? "#FF4522" : "#E4E6EC";
      const opacity = active ? (0.82 + (i / totalTicks) * 0.18).toFixed(2) : "1";
      ticksSvg += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${stroke}" stroke-opacity="${opacity}" stroke-width="5.3" stroke-linecap="round" />`;
    }

    return `
      <svg class="gauge-svg" viewBox="0 0 224 122" aria-hidden="true">
        ${ticksSvg}
      </svg>
    `;
  }

  function renderGaugeCard(view) {
    const dict = t();
    const activePid = getActiveProvider(view);
    const meta = getProviderMeta(activePid);
    const pState = getProviderState(view, activePid);
    const snap = pState?.snapshot;
    const primary = getPrimaryGroup(snap, activePid);
    const card = $("gauge-card");

    // Case 1: API Key / cloud API billing mode (groups empty, non-subscription plan)
    if (isApiKeyMode(snap)) {
      const apiPlanLabel = String(snap?.plan || "API Key").trim() || "API Key";
      const apiTitle = /api\s*key/i.test(apiPlanLabel)
        ? dict.apiKeyTitle
        : apiPlanLabel;
      card.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.gaugeTitle)}</h2>
          <span class="chip-muted">${escapeHtml(apiPlanLabel)}</span>
        </div>
        <div class="gauge-empty">
          <span class="gauge-state-icon" aria-hidden="true">
            <svg viewBox="0 0 18 18" width="18" height="18" fill="none">
              <circle cx="6.2" cy="9" r="2.8" stroke="currentColor" stroke-width="1.6"/>
              <path d="M9 9h6.4M12.8 9v2.2M15 9v1.6" stroke="#FF4522" stroke-width="1.6" stroke-linecap="round"/>
            </svg>
          </span>
          <span class="gauge-state-title">${escapeHtml(apiTitle)}</span>
          <p class="gauge-empty-sub">${escapeHtml(dict.apiKeyDesc)}</p>
          <div class="gauge-state-actions">
            <button type="button" class="pill-btn-light pill-btn-sm" id="btn-inline-check" ${pState?.refreshing ? "disabled" : ""}>
              ${escapeHtml(pState?.refreshing ? dict.checkingBtn(meta.cliName) : dict.recheckBtn)}
            </button>
          </div>
        </div>
      `;
      const btn = $("btn-inline-check");
      if (btn) btn.addEventListener("click", () => handleManualRefresh());
      return;
    }

    // Case 2: CLI not installed & no cached quota
    if (!primary && !pState?.detected_path) {
      const guidance = meta.installCmd
        ? dict.cliNotFoundInstall(meta.name)
        : dict.cliNotFoundAgy;
      card.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.gaugeTitle)}</h2>
          <span class="chip-muted">${escapeHtml(meta.cliName)}</span>
        </div>
        <div class="gauge-empty">
          <span class="gauge-state-icon" aria-hidden="true">
            <svg viewBox="0 0 18 18" width="18" height="18" fill="none">
              <rect x="2.5" y="3.2" width="13" height="11.6" rx="2.5" stroke="currentColor" stroke-width="1.5"/>
              <path d="M5.6 7.5l2 1.8-2 1.8M9.5 11.1h2.8" stroke="#FF4522" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </span>
          <span class="gauge-state-title">${escapeHtml(dict.cliNotFoundTitle(meta.name))}</span>
          <p class="gauge-empty-sub">${escapeHtml(guidance)}</p>
          ${meta.installCmd ? `<code class="install-cmd">${escapeHtml(meta.installCmd)}</code>` : ""}
          <div class="gauge-state-actions">
            <button type="button" class="pill-btn-dark pill-btn-sm" id="btn-inline-settings">
              ${escapeHtml(dict.openSettingsBtn)}
            </button>
          </div>
        </div>
      `;
      const settingsBtn = $("btn-inline-settings");
      if (settingsBtn) {
        settingsBtn.addEventListener("click", () => switchView("settings"));
      }
      return;
    }

    // Case 3: CLI detected, but quota has not been fetched yet
    if (!primary) {
      card.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.gaugeTitle)}</h2>
          <span class="chip-muted">0 OAuth</span>
        </div>
        <div class="gauge-empty">
          ${buildSegmentedGaugeSvg(0)}
          <p class="gauge-empty-sub">${escapeHtml(dict.emptyGaugeDesc(meta.cliName))}</p>
          <button type="button" class="pill-btn-dark" id="btn-inline-check" ${pState?.refreshing ? "disabled" : ""}>
            ${escapeHtml(pState?.refreshing ? dict.checkingBtn(meta.cliName) : dict.checkQuotaBtn)}
          </button>
        </div>
      `;
      const btn = $("btn-inline-check");
      if (btn) btn.addEventListener("click", () => handleManualRefresh());
      return;
    }

    // Case 4: Live/cached quota available (handles dual-window & single-window cleanly)
    const has5h = !!primary.five_hour;
    const hasWk = !!primary.weekly;
    const effectiveWindow = getEffectiveGaugeWindow(primary);

    const win =
      effectiveWindow === "weekly"
        ? primary.weekly || primary.five_hour
        : primary.five_hour || primary.weekly;
    const pct = win ? clampPct(win.remaining_percent) : 0;
    const resetText = formatWindowResetText(win);

    let windowControlHtml = "";
    if (has5h && hasWk) {
      windowControlHtml = `
        <div class="gauge-toggle" role="radiogroup">
          <button type="button" class="gauge-toggle-btn ${effectiveWindow === "5h" ? "active" : ""}" data-gw="5h">${escapeHtml(dict.gauge5h)}</button>
          <button type="button" class="gauge-toggle-btn ${effectiveWindow === "weekly" ? "active" : ""}" data-gw="weekly">${escapeHtml(dict.gaugeWk)}</button>
        </div>
      `;
    } else if (hasWk) {
      windowControlHtml = `<span class="chip-muted">${escapeHtml(dict.gauge7d)}</span>`;
    } else if (has5h) {
      windowControlHtml = `<span class="chip-muted">${escapeHtml(dict.gauge5h)}</span>`;
    }

    card.innerHTML = `
      <div class="card-head">
        <h2 class="card-title">${escapeHtml(dict.gaugeTitle)}</h2>
        <div class="gauge-head-right">
          ${windowControlHtml}
          <button type="button" class="gauge-arrow-btn" id="btn-gauge-models" title="${escapeHtml(dict.obsidianDetailTitle)}">
            <svg viewBox="0 0 16 16" width="11" height="11" fill="none">
              <path d="M5 11L11 5M6.2 5H11v4.8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </div>
      </div>

      <div class="gauge-stage">
        ${buildSegmentedGaugeSvg(pct)}
        <div class="gauge-center">
          <span class="gauge-num">${escapeHtml(formatCompactPct(pct))}</span><span class="gauge-unit">${escapeHtml(dict.gaugeLeft)}</span>
        </div>
      </div>

      <div class="gauge-foot-pill">
        <svg viewBox="0 0 16 16" width="12" height="12" fill="none">
          <circle cx="8" cy="8" r="5.7" stroke="#FF4522" stroke-width="1.5"/>
          <path d="M8 5v3.2l2 1.2" stroke="#FF4522" stroke-width="1.5" stroke-linecap="round"/>
        </svg>
        <span>${escapeHtml(resetText)}</span>
      </div>
    `;

    card.querySelectorAll(".gauge-toggle-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.gaugeWindow = btn.dataset.gw;
        renderGaugeCard(state.view);
      });
    });
    const arrowBtn = $("btn-gauge-models");
    if (arrowBtn) {
      arrowBtn.addEventListener("click", () => switchView("models"));
    }
  }

  function renderObsidianCard(view) {
    const dict = t();
    const activePid = getActiveProvider(view);
    const meta = getProviderMeta(activePid);
    const pState = getProviderState(view, activePid);
    const snap = pState?.snapshot;
    const groups = snap?.groups || [];

    let badgeText = dict.obsidianZeroOauth;
    if (groups.length) {
      badgeText = dict.obsidianPoolsCount(groups.length);
    } else if (isApiKeyMode(snap)) {
      badgeText = String(snap?.plan || dict.obsidianApiKey).trim() || dict.obsidianApiKey;
    } else if (!pState?.detected_path) {
      badgeText = dict.obsidianNotInstalled;
    }

    const poolRows = groups.slice(0, 2).map((g) => {
      const shortName = shortenPoolName(g.name, activePid);
      const vals = [];
      if (g.five_hour) {
        vals.push(`<span>5H ${escapeHtml(formatCompactPct(g.five_hour.remaining_percent))}</span>`);
      }
      if (g.weekly) {
        vals.push(`<span>W ${escapeHtml(formatCompactPct(g.weekly.remaining_percent))}</span>`);
      }
      const valsHtml = vals.length
        ? vals.join(`<span class="obsidian-pool-dim">·</span>`)
        : `<span>--</span>`;
      return `
        <div class="obsidian-pool-row">
          <span class="obsidian-pool-name">${escapeHtml(shortName)}</span>
          <span class="obsidian-pool-vals">${valsHtml}</span>
        </div>
      `;
    });

    const fallbackLine = pState?.detected_path || meta.engineBadge;
    const bodyHtml = poolRows.length
      ? `<div class="obsidian-pools">${poolRows.join("")}</div>`
      : `<div class="obsidian-pools"><div class="obsidian-pool-row"><span class="obsidian-pool-name">${escapeHtml(
          fallbackLine
        )}</span></div></div>`;

    const activeIdx = Math.max(0, PROVIDERS.indexOf(activePid));
    const dotsHtml = PROVIDERS.map(
      (_, idx) =>
        `<span class="obsidian-dot ${idx === activeIdx ? "active" : ""}"></span>`
    ).join("");

    $("obsidian-card").innerHTML = `
      <div class="obsidian-top">
        <div class="obsidian-title">${escapeHtml(dict.obsidianTitle).replace("\n", "<br/>")}</div>
        <span class="obsidian-outline-pill">${escapeHtml(badgeText)}</span>
      </div>

      ${bodyHtml}

      <div class="obsidian-bottom">
        <div class="obsidian-actions">
          <button type="button" class="obsidian-circle-btn" id="btn-obs-refresh" title="${escapeHtml(dict.obsidianRefreshTitle)}">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <path d="M13.2 8A5.2 5.2 0 1 1 11.7 4.3M13.2 2.5v2.4h-2.4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
          <button type="button" class="obsidian-circle-btn" id="btn-obs-models" title="${escapeHtml(dict.obsidianDetailTitle)}">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <path d="M4.8 11.2L11.2 4.8M6.2 4.8h5v5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </div>
        <div class="obsidian-dots" aria-hidden="true">
          ${dotsHtml}
        </div>
      </div>
    `;

    const obsRefresh = $("btn-obs-refresh");
    if (obsRefresh) obsRefresh.addEventListener("click", () => handleManualRefresh());
    const obsModels = $("btn-obs-models");
    if (obsModels) obsModels.addEventListener("click", () => switchView("models"));
  }

  function parseMonthDayDate(dateStr) {
    if (!dateStr) return null;
    if (/^\d{4}-\d{2}-\d{2}$/.test(dateStr)) {
      const dt = new Date(`${dateStr}T12:00:00`);
      return Number.isNaN(dt.getTime()) ? null : dt;
    }
    const m = /^(\d{2})-(\d{2})$/.exec(dateStr);
    if (!m) return null;
    const now = new Date();
    const month = Number(m[1]) - 1;
    const day = Number(m[2]);
    let year = now.getFullYear();
    const candidate = new Date(year, month, day, 12, 0, 0);
    if (candidate.getTime() - now.getTime() > 14 * 86400 * 1000) {
      year -= 1;
    }
    return new Date(year, month, day, 12, 0, 0);
  }

  function niceAxisMax(rawMax) {
    if (rawMax <= 0) return 3;
    const stepRaw = (rawMax * 1.1) / 3;
    const mag = Math.pow(10, Math.floor(Math.log10(stepRaw)));
    const norm = stepRaw / mag;
    let niceNorm = 1;
    if (norm <= 1) niceNorm = 1;
    else if (norm <= 1.5) niceNorm = 1.5;
    else if (norm <= 2) niceNorm = 2;
    else if (norm <= 2.5) niceNorm = 2.5;
    else if (norm <= 3) niceNorm = 3;
    else if (norm <= 4) niceNorm = 4;
    else if (norm <= 5) niceNorm = 5;
    else if (norm <= 6) niceNorm = 6;
    else if (norm <= 8) niceNorm = 8;
    else niceNorm = 10;
    return niceNorm * mag * 3;
  }

  function buildChartSeries(rangeData, sourceTotals) {
    const dict = t();
    if (!rangeData || !sourceTotals) return [];

    // For Today: render 4-capsule breakdown chart (Input / Cache / Output / Think)
    if (state.tokenRange === "today") {
      return [
        { label: dict.tokInput, detail: dict.tokInput, value: sourceTotals.input_tokens || 0 },
        { label: dict.tokCache, detail: dict.tokCache, value: sourceTotals.cached_input_tokens || 0 },
        { label: dict.tokOutput, detail: dict.tokOutput, value: sourceTotals.output_tokens || 0 },
        { label: dict.tokReason, detail: dict.tokReason, value: sourceTotals.reasoning_tokens || 0 },
      ];
    }

    const daily = rangeData.daily || [];
    const src = getEffectiveTokenSource();
    const pickVal = (d) => {
      if (src === "antigravity") return d.antigravity_tokens || 0;
      if (src === "gemini") return d.gemini_tokens || 0;
      if (src === "codex") return d.codex_tokens || 0;
      if (src === "claude") return d.claude_tokens || 0;
      return d.total_tokens || 0;
    };

    if (state.tokenRange === "last_7d") {
      return daily.map((d) => {
        const dt = parseMonthDayDate(d.date);
        const wd = dt ? dict.weekdays[dt.getDay()] : d.date;
        const mmdd = d.date.length === 10 ? d.date.slice(5) : d.date;
        return {
          label: wd,
          detail: mmdd,
          value: pickVal(d),
        };
      });
    }

    // For 30D: bucket into 10 clean 3-day capsules
    const buckets = [];
    const chunkSize = 3;
    for (let i = 0; i < daily.length; i += chunkSize) {
      const slice = daily.slice(i, i + chunkSize);
      const sum = slice.reduce((acc, item) => acc + pickVal(item), 0);
      const firstRaw = slice[0]?.date || "";
      const lastRaw = slice[slice.length - 1]?.date || "";
      const first = firstRaw.length === 10 ? firstRaw.slice(5) : firstRaw;
      const last = lastRaw.length === 10 ? lastRaw.slice(5) : lastRaw;
      buckets.push({
        label: first.replace("-", "/"),
        detail: first === last ? first : `${first}~${last}`,
        value: sum,
      });
    }
    return buckets;
  }

  function renderHatchedCapsuleSvg(series, selectedIdx) {
    const dict = t();
    const W = 432;
    const H = 172;
    const padL = 42;
    const padR = 12;
    const padT = 12;
    const padB = 24;
    const plotW = W - padL - padR;
    const plotH = H - padT - padB;

    const maxRaw = Math.max(...series.map((s) => s.value), 1);
    const maxVal = niceAxisMax(maxRaw);
    const nonZero = series.filter((s) => s.value > 0);
    const avgVal = nonZero.length
      ? nonZero.reduce((a, b) => a + b.value, 0) / nonZero.length
      : 0;

    const yTicks = [0, maxVal / 3, (maxVal * 2) / 3, maxVal];
    let yAxisSvg = `<line x1="${padL}" y1="${(padT + plotH).toFixed(1)}" x2="${W - padR}" y2="${(padT + plotH).toFixed(1)}" stroke="#141518" stroke-opacity="0.06" stroke-width="1" />`;
    yTicks.forEach((v, idx) => {
      const y = (padT + plotH - (v / maxVal) * plotH).toFixed(1);
      yAxisSvg += `<text x="${padL - 8}" y="${Number(y) + 3.5}" text-anchor="end" font-size="9.5" font-family="SF Mono, ui-monospace, Consolas, Menlo, monospace" fill="#9CA3AF">${escapeHtml(
        idx === 0 ? "0" : formatAxisTokens(v)
      )}</text>`;
    });

    const count = series.length;
    const slotW = plotW / Math.max(count, 1);
    const barW = Math.min(28, Math.max(18, slotW * 0.56));
    const rx = (barW / 2).toFixed(1);
    const minBarH = Math.max(18, barW * 0.72);

    let barsSvg = "";
    series.forEach((item, i) => {
      const cx = padL + slotW * (i + 0.5);
      const x = (cx - barW / 2).toFixed(1);
      const rawH = item.value > 0 ? (item.value / maxVal) * plotH : 0;
      const barH = item.value > 0 ? Math.max(minBarH, rawH) : 10;
      const y = (padT + plotH - barH).toFixed(1);
      const isSelected = i === selectedIdx;
      const fill =
        item.value === 0
          ? "#ECEEF2"
          : isSelected
            ? "#FF4522"
            : "url(#hatch-capsule)";
      const labelColor = isSelected ? "#141518" : "#8B919D";
      const labelWeight = isSelected ? "700" : "500";
      const fontSize = count > 8 ? "8.5" : "10";

      barsSvg += `
        <g class="bar-hit ${isSelected ? "selected" : ""}" data-bar-idx="${i}">
          <rect x="${(cx - slotW / 2).toFixed(1)}" y="${padT}" width="${slotW.toFixed(1)}" height="${plotH + padB}" fill="transparent" />
          <rect class="bar-shape" x="${x}" y="${y}" width="${barW.toFixed(1)}" height="${barH.toFixed(1)}" rx="${rx}" ry="${rx}" fill="${fill}" />
          <text class="bar-label" x="${cx.toFixed(1)}" y="${H - 5}" text-anchor="middle" font-size="${fontSize}" font-weight="${labelWeight}" fill="${labelColor}">${escapeHtml(item.label)}</text>
        </g>
      `;
    });

    let avgOverlaySvg = "";
    if (avgVal > 0 && state.tokenRange !== "today") {
      const avgY = Math.max(
        padT + 11,
        Math.min(padT + plotH - 12, padT + plotH - (avgVal / maxVal) * plotH)
      );
      const tagText = dict.avgPrefix(formatAxisTokens(avgVal));
      const tagW = Math.max(52, measurePillTextWidth(tagText) + 16);
      const tagX = W - padR - tagW + 2;
      avgOverlaySvg = `
        <line x1="${padL}" y1="${avgY.toFixed(1)}" x2="${tagX - 5}" y2="${avgY.toFixed(1)}" stroke="#8B919D" stroke-opacity="0.55" stroke-width="1.2" stroke-dasharray="2.5 3.5" />
        <rect x="${tagX.toFixed(1)}" y="${(avgY - 9.5).toFixed(1)}" width="${tagW.toFixed(1)}" height="19" rx="9.5" fill="#141518" />
        <text x="${(tagX + tagW / 2).toFixed(1)}" y="${(avgY + 3.4).toFixed(1)}" text-anchor="middle" font-size="9.5" font-weight="600" font-family="SF Mono, ui-monospace, Consolas, Menlo, monospace" fill="#FFFFFF">${escapeHtml(tagText)}</text>
      `;
    }

    return `
      <svg class="capsule-chart-svg" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid meet">
        <defs>
          <pattern id="hatch-capsule" width="6" height="6" patternTransform="rotate(-45)" patternUnits="userSpaceOnUse">
            <rect width="6" height="6" fill="#E7E9EF" />
            <line x1="0" y1="0" x2="0" y2="6" stroke="#C9CED8" stroke-width="2" />
          </pattern>
        </defs>
        ${yAxisSvg}
        ${barsSvg}
        ${avgOverlaySvg}
      </svg>
    `;
  }

  function buildSourceTabsHtml(rangeData) {
    const dict = t();
    const activePid = getActiveProvider();
    const effectiveSrc = getEffectiveTokenSource();

    const makeTooltip = (label, key) => {
      const st = getSourceTotalsByKey(rangeData, key);
      if (!st) return label;
      return `${label}: ${formatTokens(st.total_tokens)} (${dict.turnsCount(st.turns)})`;
    };

    if (state.tokenScope === "all") {
      const items = [
        { key: "all", label: dict.srcAll },
        { key: "antigravity", label: dict.srcAgy },
        { key: "gemini", label: dict.srcGemini },
        { key: "codex", label: dict.srcCodex },
        { key: "claude", label: dict.srcClaude },
      ];
      return `
        <div class="source-tabs" role="tablist">
          ${items
            .map(
              (it) => `
            <button type="button" class="source-pill ${effectiveSrc === it.key ? "active" : ""}" data-src="${it.key}" title="${escapeHtml(makeTooltip(it.label, it.key))}">
              ${escapeHtml(it.label)}
            </button>
          `
            )
            .join("")}
        </div>
      `;
    }

    if (activePid === "antigravity") {
      const items = [
        { key: "all", label: dict.srcAll },
        { key: "antigravity", label: dict.srcAgy },
        { key: "gemini", label: dict.srcGeminiFull },
      ];
      return `
        <div class="source-tabs" role="tablist">
          ${items
            .map(
              (it) => `
            <button type="button" class="source-pill ${effectiveSrc === it.key ? "active" : ""}" data-src="${it.key}" title="${escapeHtml(makeTooltip(it.label, it.key))}">
              ${escapeHtml(it.label)}
            </button>
          `
            )
            .join("")}
        </div>
      `;
    }

    const meta = getProviderMeta(activePid);
    const label = activePid === "codex" ? dict.srcCodex : dict.srcClaudeFull;
    const sessCount =
      activePid === "codex"
        ? state.tokenReport?.codex_sessions || 0
        : state.tokenReport?.claude_sessions || 0;
    const hintText = sessCount
      ? `${meta.logHint} · ${dict.sessionsCount(sessCount)}`
      : meta.logHint;

    return `
      <div class="source-tabs" role="tablist">
        <button type="button" class="source-pill active" data-src="all" title="${escapeHtml(makeTooltip(label, "all"))}">
          ${escapeHtml(label)}
        </button>
        <span class="source-hint-chip" title="${escapeHtml(hintText)}">${escapeHtml(hintText)}</span>
      </div>
    `;
  }

  function renderAnalyticsCard() {
    const dict = t();
    const card = $("analytics-card");
    const rangeData = getActiveRangeData();
    const totals = getSourceTotals(rangeData);

    const headerHtml = `
      <div class="card-head">
        <h2 class="card-title">${escapeHtml(dict.analyticsTitle)}</h2>
        <div class="analytics-head-controls">
          <div class="scope-pills" role="radiogroup">
            <button type="button" class="scope-btn ${state.tokenScope === "current" ? "active" : ""}" data-scope="current">${escapeHtml(dict.scopeCurrent)}</button>
            <button type="button" class="scope-btn ${state.tokenScope === "all" ? "active" : ""}" data-scope="all">${escapeHtml(dict.scopeAll)}</button>
          </div>
          <div class="range-pills" role="radiogroup">
            <button type="button" class="range-btn ${state.tokenRange === "today" ? "active" : ""}" data-range="today">${escapeHtml(dict.rangeToday)}</button>
            <button type="button" class="range-btn ${state.tokenRange === "last_7d" ? "active" : ""}" data-range="last_7d">${escapeHtml(dict.range7d)}</button>
            <button type="button" class="range-btn ${state.tokenRange === "last_30d" ? "active" : ""}" data-range="last_30d">${escapeHtml(dict.range30d)}</button>
          </div>
        </div>
      </div>

      ${buildSourceTabsHtml(rangeData)}
    `;

    if (state.tokenScanning && !state.tokenReport) {
      card.innerHTML = `
        ${headerHtml}
        <div class="inline-state-box">
          ${state.showTokenLoading ? '<div class="pulse-bar"></div>' : ""}
          <span>${escapeHtml(dict.tokensScanning)}</span>
        </div>
      `;
      state.currentSeries = [];
      wireAnalyticsControls(card);
      return;
    }

    if (!totals || totals.total_tokens === 0) {
      card.innerHTML = `
        ${headerHtml}
        <div class="inline-state-box">
          <span>${escapeHtml(dict.tokensEmpty)}</span>
        </div>
      `;
      state.currentSeries = [];
      wireAnalyticsControls(card);
      return;
    }

    const series = buildChartSeries(rangeData, totals);
    state.currentSeries = series;
    let peakIdx = 0;
    series.forEach((s, idx) => {
      if (s.value >= series[peakIdx].value) peakIdx = idx;
    });
    const selectedIdx =
      state.selectedBarIdx != null && state.selectedBarIdx < series.length
        ? state.selectedBarIdx
        : peakIdx;
    const selectedItem = series[selectedIdx] || series[0];

    const metricLabel =
      state.tokenRange === "today"
        ? dict.chartMetricBreakdown
        : dict.chartMetricTotal;

    card.innerHTML = `
      ${headerHtml}

      <div class="chart-subbar">
        <div class="chart-legend-left">
          <span class="legend-sq"></span>
          <span class="chart-metric-name">${escapeHtml(metricLabel)}</span>
          <span class="chart-metric-chip">${escapeHtml(formatTokens(totals.total_tokens))}</span>
          <span class="chart-metric-chip">${escapeHtml(dict.turnsCount(totals.turns))}</span>
        </div>
        <span class="chart-selected-readout">${escapeHtml(
          `${selectedItem.detail} · ${formatTokens(selectedItem.value)}`
        )}</span>
      </div>

      <div class="chart-stage">
        ${renderHatchedCapsuleSvg(series, selectedIdx)}
      </div>

      <div class="mini-pills-grid">
        <div class="mini-pill-card">
          <span class="mini-pill-icon" aria-hidden="true">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <path d="M8 12.5V3.5M4.5 7L8 3.5 11.5 7" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </span>
          <div class="mini-pill-copy">
            <span class="mini-pill-lbl">${escapeHtml(dict.tokInput)}</span>
            <span class="mini-pill-val">${escapeHtml(formatTokens(totals.input_tokens))}</span>
          </div>
        </div>

        <div class="mini-pill-card">
          <span class="mini-pill-icon" aria-hidden="true">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <path d="M8 3.5v9M4.5 9L8 12.5 11.5 9" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </span>
          <div class="mini-pill-copy">
            <span class="mini-pill-lbl">${escapeHtml(dict.tokOutput)}</span>
            <span class="mini-pill-val">${escapeHtml(formatTokens(totals.output_tokens))}</span>
          </div>
        </div>

        <div class="mini-pill-card">
          <span class="mini-pill-icon" aria-hidden="true">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <circle cx="8" cy="7" r="3.6" stroke="currentColor" stroke-width="1.5"/>
              <path d="M6.4 12.6h3.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
            </svg>
          </span>
          <div class="mini-pill-copy">
            <span class="mini-pill-lbl">${escapeHtml(dict.tokReason)}</span>
            <span class="mini-pill-val">${escapeHtml(formatTokens(totals.reasoning_tokens))}</span>
          </div>
        </div>

        <div class="mini-pill-card featured">
          <span class="mini-pill-icon" aria-hidden="true">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none">
              <ellipse cx="8" cy="4.8" rx="4.5" ry="2" stroke="currentColor" stroke-width="1.5"/>
              <path d="M3.5 4.8v6.4c0 1.1 2 2 4.5 2s4.5-.9 4.5-2V4.8" stroke="currentColor" stroke-width="1.5"/>
            </svg>
          </span>
          <div class="mini-pill-copy">
            <span class="mini-pill-lbl">${escapeHtml(dict.tokCache)}</span>
            <span class="mini-pill-val">${escapeHtml(formatTokens(totals.cached_input_tokens))}</span>
          </div>
        </div>
      </div>
    `;

    wireAnalyticsControls(card);
  }

  function wireAnalyticsControls(card) {
    card.querySelectorAll(".scope-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const nextScope = btn.dataset.scope;
        if (nextScope === state.tokenScope) return;
        state.tokenScope = nextScope;
        state.tokenSource = "all";
        state.selectedBarIdx = null;
        scanLocalTokens();
      });
    });

    card.querySelectorAll(".range-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.tokenRange = btn.dataset.range;
        state.selectedBarIdx = null;
        renderHeroRibbon(state.view);
        renderAnalyticsCard();
        renderModelsView(state.view);
      });
    });

    card.querySelectorAll(".source-pill").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.tokenSource = btn.dataset.src;
        state.selectedBarIdx = null;
        renderHeroRibbon(state.view);
        renderAnalyticsCard();
        renderModelsView(state.view);
      });
    });

    card.querySelectorAll(".bar-hit").forEach((el) => {
      el.addEventListener("click", () => {
        const nextIdx = Number(el.dataset.barIdx);
        state.selectedBarIdx = nextIdx;
        card.querySelectorAll(".bar-hit").forEach((node) => {
          const idx = Number(node.dataset.barIdx);
          const item = state.currentSeries[idx];
          const isSel = idx === nextIdx;
          node.classList.toggle("selected", isSel);
          const shape = node.querySelector(".bar-shape");
          if (shape && item) {
            shape.setAttribute(
              "fill",
              item.value === 0 ? "#ECEEF2" : isSel ? "#FF4522" : "url(#hatch-capsule)"
            );
          }
          const lbl = node.querySelector(".bar-label");
          if (lbl) {
            lbl.setAttribute("fill", isSel ? "#141518" : "#8B919D");
            lbl.setAttribute("font-weight", isSel ? "700" : "500");
          }
        });
        const readout = card.querySelector(".chart-selected-readout");
        const chosen = state.currentSeries[nextIdx];
        if (readout && chosen) {
          readout.textContent = `${chosen.detail} · ${formatTokens(chosen.value)}`;
        }
      });
    });
  }

  function renderHatchedQuotaBar(label, win, isAccent) {
    const dict = t();
    if (!win) return "";
    const pct = clampPct(win.remaining_percent);
    const used = Math.max(0, 100 - pct).toFixed(2);
    const resetText = formatWindowResetText(win);
    return `
      <div class="hatched-bar-block">
        <div class="hatched-bar-top">
          <span class="hatched-bar-label">${escapeHtml(label)}</span>
          <span class="hatched-bar-val ${isAccent ? "accent" : ""}">${pct.toFixed(2)}%</span>
        </div>
        <div class="hatched-track">
          <div class="hatched-fill ${isAccent ? "accent" : ""}" style="width:${pct.toFixed(2)}%"></div>
        </div>
        <div class="hatched-bar-sub">
          <span>${escapeHtml(dict.usedPrefix(used))}</span>
          <span>${escapeHtml(resetText)}</span>
        </div>
      </div>
    `;
  }

  function renderModelsView(view) {
    const dict = t();
    const activePid = getActiveProvider(view);
    const meta = getProviderMeta(activePid);
    const pState = getProviderState(view, activePid);
    const snap = pState?.snapshot;
    const poolsCard = $("pools-card");
    const leaderCard = $("leaderboard-card");

    const groups = snap?.groups || [];
    if (isApiKeyMode(snap)) {
      const apiPlanLabel = String(snap?.plan || "API Key").trim() || "API Key";
      const apiTitle = /api\s*key/i.test(apiPlanLabel)
        ? dict.apiKeyTitle
        : apiPlanLabel;
      poolsCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.poolsCardTitle)}</h2>
          <span class="chip-muted">${escapeHtml(apiPlanLabel)}</span>
        </div>
        <div class="inline-state-box">
          <span class="gauge-state-title">${escapeHtml(apiTitle)}</span>
          <span>${escapeHtml(dict.apiKeyDesc)}</span>
        </div>
      `;
    } else if (!groups.length && !pState?.detected_path) {
      const guidance = meta.installCmd
        ? dict.cliNotFoundInstall(meta.name)
        : dict.cliNotFoundAgy;
      poolsCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.poolsCardTitle)}</h2>
          <span class="chip-muted">${escapeHtml(meta.cliName)}</span>
        </div>
        <div class="inline-state-box">
          <span class="gauge-state-title">${escapeHtml(dict.cliNotFoundTitle(meta.name))}</span>
          <span>${escapeHtml(guidance)}</span>
          ${meta.installCmd ? `<code class="install-cmd">${escapeHtml(meta.installCmd)}</code>` : ""}
          <button type="button" class="pill-btn-dark pill-btn-sm" id="btn-models-settings">${escapeHtml(dict.openSettingsBtn)}</button>
        </div>
      `;
      const btn = $("btn-models-settings");
      if (btn) btn.addEventListener("click", () => switchView("settings"));
    } else if (!groups.length) {
      poolsCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.poolsCardTitle)}</h2>
          <span class="chip-muted">${escapeHtml(meta.poolsBadge)}</span>
        </div>
        <div class="inline-state-box">
          <span>${escapeHtml(dict.emptyGaugeDesc(meta.cliName))}</span>
          <button type="button" class="pill-btn-dark" id="btn-models-check">${escapeHtml(dict.checkQuotaBtn)}</button>
        </div>
      `;
      const btn = $("btn-models-check");
      if (btn) btn.addEventListener("click", () => handleManualRefresh());
    } else {
      const boxes = groups
        .map((g, idx) => {
          const modelsList = g.models || [];
          const modelsLine = modelsList.join(" · ");
          const has5h = !!g.five_hour;
          return `
            <div class="pool-box">
              <div class="pool-box-head">
                <span class="pool-box-title">${escapeHtml(g.name)}</span>
                ${
                  modelsList.length
                    ? `<span class="chip-muted">${escapeHtml(dict.modelsCount(modelsList.length))}</span>`
                    : ""
                }
              </div>
              ${modelsLine ? `<div class="pool-models-list">${escapeHtml(modelsLine)}</div>` : ""}
              ${renderHatchedQuotaBar(dict.fiveHourLabel, g.five_hour, idx === 0)}
              ${renderHatchedQuotaBar(dict.weeklyLabel, g.weekly, idx === 0 && !has5h)}
            </div>
          `;
        })
        .join("");

      const planInfo = formatPlanTier(snap?.plan, activePid);
      const planChipHtml = planInfo
        ? `<span class="tag-pill tag-plan ${planInfo.tierClass}" title="${escapeHtml(
            dict.planTooltip(meta.engineBadge, planInfo.raw)
          )}">${planInfo.icon}${escapeHtml(planInfo.label)}</span>`
        : "";

      poolsCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.poolsCardTitle)}</h2>
          <div class="card-head-chips">
            ${planChipHtml}
            <span class="chip-muted">${escapeHtml(meta.poolsBadge)}</span>
          </div>
        </div>
        <div class="scroll-stack">${boxes}</div>
      `;
    }

    // Right card: Top Models Leaderboard
    const rangeData = getActiveRangeData();
    const effectiveSrc = getEffectiveTokenSource();
    const rawModels = rangeData?.models || [];
    const filteredModels =
      effectiveSrc === "all"
        ? rawModels
        : rawModels.filter((m) => String(m.source || "").toLowerCase() === effectiveSrc);
    const models = filteredModels.slice(0, 8);
    const scopeLabel =
      state.tokenScope === "all" ? dict.leaderboardAllScope : meta.shortName;

    if (!models.length) {
      leaderCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.leaderboardTitle)}</h2>
          <span class="chip-muted">${escapeHtml(dict.leaderboardBadge(getRangeLabel(state.tokenRange), scopeLabel))}</span>
        </div>
        <div class="inline-state-box">
          <span>${escapeHtml(state.tokenScanning ? dict.tokensScanning : dict.tokensEmpty)}</span>
        </div>
      `;
    } else {
      const maxTok = Math.max(...models.map((m) => m.totals?.total_tokens || 0), 1);
      const showSourceTag = state.tokenScope === "all" || activePid === "antigravity";
      const rows = models
        .map((m, idx) => {
          const mt = m.totals || {};
          const pct = Math.max(4, ((mt.total_tokens || 0) / maxTok) * 100);
          const isTop = idx === 0;
          const srcTag = showSourceTag && m.source
            ? `<span class="model-src-tag">${escapeHtml(formatSourceShortTag(m.source))}</span>`
            : "";
          return `
            <div class="model-leader-row ${isTop ? "top-one" : ""}">
              <div class="hatched-bar-top">
                <div class="model-name-wrap">
                  <span class="model-name-mono">${escapeHtml(m.model)}</span>
                  ${srcTag}
                </div>
                <span class="hatched-bar-val">${escapeHtml(formatTokens(mt.total_tokens))}</span>
              </div>
              <div class="hatched-track">
                <div class="hatched-fill ${isTop ? "accent" : ""}" style="width:${pct.toFixed(1)}%"></div>
              </div>
              <div class="hatched-bar-sub">
                <span>${escapeHtml(dict.tokInput)} ${escapeHtml(formatTokens(mt.input_tokens))} · ${escapeHtml(dict.tokCache)} ${escapeHtml(formatTokens(mt.cached_input_tokens))}</span>
                <span>${escapeHtml(dict.turnsCount(mt.turns || 0))}</span>
              </div>
            </div>
          `;
        })
        .join("");

      leaderCard.innerHTML = `
        <div class="card-head">
          <h2 class="card-title">${escapeHtml(dict.leaderboardTitle)}</h2>
          <span class="chip-muted">${escapeHtml(dict.leaderboardBadge(getRangeLabel(state.tokenRange), scopeLabel))}</span>
        </div>
        <div class="scroll-stack">${rows}</div>
      `;
    }
  }

  function renderSettings(view) {
    if (!view) return;
    const dict = t();
    const s = view.settings || {};

    const langPref = s.language || "auto";
    $("badge-language").textContent =
      langPref === "auto" ? dict.settingsLanguageAuto : dict.settingsLanguageManual;

    document.querySelectorAll("#language-segmented .seg-item").forEach((btn) => {
      const active = btn.dataset.lang === langPref;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-checked", String(active));
    });

    document.querySelectorAll("#interval-segmented .seg-item").forEach((btn) => {
      const val = Number(btn.dataset.interval);
      const active = val === Number(s.refresh_interval_minutes || 0);
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-checked", String(active));
    });

    const trayProv = s.tray_provider || "active";
    $("badge-tray-provider").textContent =
      trayProv === "active"
        ? dict.trayProviderFollows
        : getProviderMeta(trayProv).name;

    document.querySelectorAll("#tray-provider-segmented .seg-item").forEach((btn) => {
      const active = btn.dataset.trayProvider === trayProv;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-checked", String(active));
    });

    $("opt-tray-title").checked = !!s.show_tray_title;
    $("opt-mask-account").checked = !!s.mask_account;

    PROVIDERS.forEach((pid) => {
      const meta = getProviderMeta(pid);
      const pState = getProviderState(view, pid);
      const input = $(meta.inputId);
      const dot = $(meta.dotId);
      const statusEl = $(meta.statusId);

      if (input && document.activeElement !== input) {
        input.value = s[meta.customPathKey] || "";
      }
      if (dot) {
        dot.className = "prov-dot";
        dot.classList.add(pState?.detected_path ? "detected" : "missing");
      }
      if (statusEl) {
        if (pState?.detected_path) {
          statusEl.textContent = pState.detected_path;
          statusEl.title = pState.detected_path;
          statusEl.classList.add("found");
        } else {
          statusEl.textContent = dict.cliNotDetected;
          statusEl.title = "";
          statusEl.classList.remove("found");
        }
      }
    });
  }

  function renderStatusbar(view) {
    const dict = t();
    const activePid = getActiveProvider(view);
    const meta = getProviderMeta(activePid);
    const pState = getProviderState(view, activePid);
    const refreshingCount = view?.providers
      ? PROVIDERS.filter((pid) => !!view.providers[pid]?.refreshing).length
      : view?.refreshing
        ? 1
        : 0;

    if (refreshingCount > 1) {
      $("status-text").textContent = dict.statusRefreshingAll;
    } else if (pState?.refreshing) {
      $("status-text").textContent = dict.statusRefreshing(meta.cliName);
    } else if (state.tokenScanning) {
      $("status-text").textContent = dict.statusScanning;
    } else if (pState?.cooldown_remaining_secs) {
      $("status-text").textContent = dict.statusCooldown(
        pState.cooldown_remaining_secs
      );
    } else {
      const mins = view?.settings?.refresh_interval_minutes || 0;
      $("status-text").textContent =
        mins > 0 ? dict.statusAuto(mins) : dict.statusManual;
    }

    const updatedIso = pState?.snapshot?.fetched_at || state.tokenReport?.scanned_at;
    $("updated-time").textContent = updatedIso
      ? dict.updatedPrefix(formatRelativeTime(updatedIso))
      : dict.notChecked;
  }

  function syncChromeStatus(view) {
    const pState = getActiveProviderState(view);
    const err = pState?.last_error || state.tokenError || state.uiError;
    if (err) {
      $("error-text").textContent = err;
      $("error-banner").classList.remove("hidden");
    } else {
      $("error-banner").classList.add("hidden");
    }
    $("btn-refresh").classList.toggle(
      "spinning",
      !!(pState?.refreshing || state.showTokenLoading)
    );
  }

  function renderTokenSections() {
    if (!state.view) return;
    syncChromeStatus(state.view);
    renderHeroRibbon(state.view);
    renderAnalyticsCard();
    renderModelsView(state.view);
    renderStatusbar(state.view);
  }

  function computeQuotaRenderKey(view) {
    const activePid = getActiveProvider(view);
    const pState = getProviderState(view, activePid);
    return JSON.stringify([
      state.lang,
      activePid,
      state.gaugeWindow,
      !!pState?.refreshing,
      pState?.detected_path || "",
      pState?.snapshot?.fetched_at || "",
      pState?.snapshot?.plan || "",
      pState?.snapshot?.groups || null,
    ]);
  }

  function renderAll(view) {
    const prevActive = state.view ? getActiveProvider(state.view) : null;
    state.view = view;
    const activePid = getActiveProvider(view);
    const providerSwitched = !!(prevActive && prevActive !== activePid);
    const prevLang = state.lang;
    state.lang = resolveLanguage(view);
    state.pinned = !!view?.settings?.pinned;
    applyStaticStrings();

    // Clear stale scoped token report BEFORE rendering so another provider's bars never flash
    const shouldRescanTokens = providerSwitched && state.tokenScope === "current";
    if (shouldRescanTokens) {
      state.tokenSource = "all";
      state.selectedBarIdx = null;
      state.tokenReport = null;
      state.tokenScanning = true;
      state.showTokenLoading = false;
    }

    renderProviderRibbon(view);
    syncChromeStatus(view);
    $("btn-pin").classList.toggle("active", state.pinned);
    $("btn-pin").setAttribute("aria-pressed", String(state.pinned));
    $("btn-mask").classList.toggle("active", !!view?.settings?.mask_account);

    renderHeroRibbon(view);

    const quotaKey = computeQuotaRenderKey(view);
    if (quotaKey !== state.lastQuotaKey) {
      state.lastQuotaKey = quotaKey;
      renderGaugeCard(view);
      renderObsidianCard(view);
    }

    if (
      prevLang !== state.lang ||
      providerSwitched ||
      !$("analytics-card").childElementCount
    ) {
      renderAnalyticsCard();
    }
    renderModelsView(view);
    renderSettings(view);
    renderStatusbar(view);

    if (shouldRescanTokens) {
      scanLocalTokens(activePid, { skipInitialRender: true });
    }
  }

  function switchView(nextView) {
    state.activeView = nextView;
    document.querySelectorAll("#pill-nav .nav-pill").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.view === nextView);
    });
    $("provider-ribbon").classList.toggle("hidden", nextView === "settings");
    $("view-overview").classList.toggle("hidden", nextView !== "overview");
    $("view-models").classList.toggle("hidden", nextView !== "models");
    $("view-settings").classList.toggle("hidden", nextView !== "settings");
  }

  function saveSettingsPatch(patch) {
    if (!state.view) return Promise.resolve();
    state.uiError = null;
    const prevPatchValues = {};
    for (const key of Object.keys(patch)) {
      prevPatchValues[key] = state.view.settings ? state.view.settings[key] : undefined;
    }
    state.view = {
      ...state.view,
      settings: { ...(state.view.settings || {}), ...patch },
    };

    state.saveQueue = state.saveQueue
      .catch(() => {})
      .then(async () => {
        if (!state.view) return;
        const nextSettings = { ...(state.view.settings || {}), ...patch };
        try {
          // Backend emits `quota-state-updated`, avoiding double full re-renders.
          await invoke("update_settings", { settings: nextSettings });
        } catch (err) {
          state.uiError = t().saveFailed(err);
          if (state.view) {
            state.view = {
              ...state.view,
              settings: { ...(state.view.settings || {}), ...prevPatchValues },
            };
            renderAll(state.view);
          } else {
            syncChromeStatus(state.view);
          }
        }
      });
    return state.saveQueue;
  }

  function scanLocalTokens(explicitProvider, options = {}) {
    const providerArg =
      explicitProvider ||
      (state.tokenScope === "all" ? "all" : getActiveProvider());
    const seq = ++state.tokenScanSeq;
    const scopeChanged = providerArg !== state.lastTokenScopeKey;
    state.lastTokenScopeKey = providerArg;
    state.tokenScanning = true;
    state.showTokenLoading = false;
    state.tokenError = null;

    // Clear stale report and immediately render scanning state when switching provider/scope
    if (scopeChanged) {
      state.tokenReport = null;
      state.selectedBarIdx = null;
      if (!options.skipInitialRender && state.view) {
        renderTokenSections();
      }
    }

    const loadingTimer = setTimeout(() => {
      if (state.tokenScanSeq === seq && state.tokenScanning) {
        state.showTokenLoading = true;
        renderTokenSections();
      }
    }, 180);

    return invoke("get_local_token_usage", { provider: providerArg })
      .then((report) => {
        if (state.tokenScanSeq !== seq) return;
        state.tokenReport = report;
        state.selectedBarIdx = null;
      })
      .catch((err) => {
        if (state.tokenScanSeq !== seq) return;
        state.tokenError = String(err);
      })
      .finally(() => {
        clearTimeout(loadingTimer);
        if (state.tokenScanSeq !== seq) return;
        state.tokenScanning = false;
        state.showTokenLoading = false;
        renderTokenSections();
      });
  }

  function handleSelectProvider(providerId) {
    if (!PROVIDERS.includes(providerId)) return Promise.resolve();
    if (state.view && getActiveProvider(state.view) === providerId) return Promise.resolve();

    const seq = ++state.providerSwitchSeq;
    const prevProvider = state.view ? getActiveProvider(state.view) : null;
    state.pendingProviderTarget = providerId;
    state.uiError = null;
    state.tokenSource = "all";
    state.selectedBarIdx = null;

    // Optimistically reflect provider switch immediately (renderAll triggers scoped token rescan)
    if (state.view) {
      const nextP = getProviderState(state.view, providerId);
      renderAll({
        ...state.view,
        active_provider: providerId,
        snapshot: nextP.snapshot,
        refreshing: nextP.refreshing,
        last_error: nextP.last_error,
        cooldown_remaining_secs: nextP.cooldown_remaining_secs,
        settings: {
          ...(state.view.settings || {}),
          active_provider: providerId,
        },
      });
    } else if (state.tokenScope === "current") {
      scanLocalTokens(providerId);
    }

    state.saveQueue = state.saveQueue
      .catch(() => {})
      .then(async () => {
        if (state.providerSwitchSeq !== seq) return;
        try {
          const updated = await invoke("set_active_provider", { provider: providerId });
          if (state.providerSwitchSeq !== seq) return;
          state.pendingProviderTarget = null;
          if (updated) {
            renderAll(updated);
          }
        } catch (err) {
          if (state.providerSwitchSeq !== seq) return;
          state.pendingProviderTarget = null;
          state.uiError = String(err);
          if (state.view && prevProvider && prevProvider !== providerId) {
            const prevP = getProviderState(state.view, prevProvider);
            renderAll({
              ...state.view,
              active_provider: prevProvider,
              snapshot: prevP.snapshot,
              refreshing: prevP.refreshing,
              last_error: prevP.last_error,
              cooldown_remaining_secs: prevP.cooldown_remaining_secs,
              settings: {
                ...(state.view.settings || {}),
                active_provider: prevProvider,
              },
            });
          } else {
            syncChromeStatus(state.view);
          }
        }
      });
    return state.saveQueue;
  }

  async function handleManualRefresh() {
    const activePid = getActiveProvider();
    state.uiError = null;
    scanLocalTokens();
    try {
      await invoke("refresh_quota", { provider: activePid, force: true });
    } catch (err) {
      state.uiError = t().refreshFailed(err);
      syncChromeStatus(state.view);
    }
  }

  async function handleRefreshAll() {
    state.uiError = null;
    scanLocalTokens();
    try {
      await invoke("refresh_all_quotas");
    } catch (err) {
      state.uiError = t().refreshFailed(err);
      syncChromeStatus(state.view);
    }
  }

  async function saveAllCustomPaths() {
    const agyVal = $("opt-agy-path").value.trim();
    const codexVal = $("opt-codex-path").value.trim();
    const claudeVal = $("opt-claude-path").value.trim();
    await saveSettingsPatch({
      custom_agy_path: agyVal || null,
      custom_codex_path: codexVal || null,
      custom_claude_path: claudeVal || null,
    });
  }

  function wireEvents() {
    document.querySelectorAll("#pill-nav .nav-pill").forEach((btn) => {
      btn.addEventListener("click", () => switchView(btn.dataset.view));
    });

    document.querySelectorAll("#provider-pills .provider-pill").forEach((btn) => {
      btn.addEventListener("click", () =>
        handleSelectProvider(btn.dataset.provider)
      );
    });

    $("btn-refresh-all").addEventListener("click", () => handleRefreshAll());

    $("btn-github").addEventListener("click", async () => {
      try {
        await invoke("open_github_repo");
      } catch (err) {
        $("error-text").textContent = String(err);
        $("error-banner").classList.remove("hidden");
      }
    });

    $("btn-refresh").addEventListener("click", () => handleManualRefresh());

    $("btn-hide").addEventListener("click", async () => {
      await invoke("hide_window");
    });

    $("btn-pin").addEventListener("click", async () => {
      if (!state.view) return;
      await saveSettingsPatch({ pinned: !state.view.settings.pinned });
    });

    $("btn-mask").addEventListener("click", async () => {
      if (!state.view) return;
      await saveSettingsPatch({ mask_account: !state.view.settings.mask_account });
    });

    document.querySelectorAll("#language-segmented .seg-item").forEach((btn) => {
      btn.addEventListener("click", async () => {
        await saveSettingsPatch({ language: btn.dataset.lang });
      });
    });

    document.querySelectorAll("#interval-segmented .seg-item").forEach((btn) => {
      btn.addEventListener("click", async () => {
        await saveSettingsPatch({
          refresh_interval_minutes: Number(btn.dataset.interval),
        });
      });
    });

    document
      .querySelectorAll("#tray-provider-segmented .seg-item")
      .forEach((btn) => {
        btn.addEventListener("click", async () => {
          await saveSettingsPatch({ tray_provider: btn.dataset.trayProvider });
        });
      });

    $("opt-tray-title").addEventListener("change", async (e) => {
      await saveSettingsPatch({ show_tray_title: e.target.checked });
    });

    $("opt-mask-account").addEventListener("change", async (e) => {
      await saveSettingsPatch({ mask_account: e.target.checked });
    });

    $("btn-save-paths").addEventListener("click", () => saveAllCustomPaths());

    ["opt-agy-path", "opt-codex-path", "opt-claude-path"].forEach((id) => {
      const el = $(id);
      if (el) {
        el.addEventListener("keydown", (e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            saveAllCustomPaths();
          }
        });
      }
    });

    $("btn-back").addEventListener("click", () => switchView("overview"));

    $("btn-quit").addEventListener("click", async () => {
      await invoke("quit_app");
    });

    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        if (state.activeView !== "overview") {
          switchView("overview");
        } else {
          invoke("hide_window");
        }
      }
    });
  }

  function waitForPaintOrTimeout(ms = 60) {
    return Promise.race([
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve))
      ),
      new Promise((resolve) => setTimeout(resolve, ms)),
    ]);
  }

  async function init() {
    state.lang = resolveLanguage(null);
    applyStaticStrings();
    wireEvents();

    await listen("quota-state-updated", (event) => {
      if (event && event.payload) {
        // Ignore superseded provider-switch events while a newer switch is in flight
        if (
          state.pendingProviderTarget &&
          event.payload.active_provider &&
          event.payload.active_provider !== state.pendingProviderTarget
        ) {
          return;
        }
        renderAll(event.payload);
      }
    });

    // Fetch initial state first so we respect smart startup default active_provider
    const initial = await invoke("get_state");
    state.view = initial;
    const scanPromise = scanLocalTokens(getActiveProvider(initial));
    await Promise.race([
      scanPromise,
      new Promise((resolve) => setTimeout(resolve, 220)),
    ]);

    renderAll(initial);
    await waitForPaintOrTimeout(60);
    await invoke("show_main_window");

    setInterval(() => {
      if (state.view) renderStatusbar(state.view);
    }, 30_000);
  }

  init().catch((err) => {
    $("error-text").textContent = String(err);
    $("error-banner").classList.remove("hidden");
    invoke("show_main_window").catch(() => {});
  });
})();
