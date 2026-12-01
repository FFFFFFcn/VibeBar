use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::pty_quota::{QuotaSnapshot, QuotaWindow};

pub const DEFAULT_ALERT_THRESHOLDS: &[u32] = &[10, 5];
pub const MIN_ALERT_THRESHOLD: u32 = 1;
pub const MAX_ALERT_THRESHOLD: u32 = 50;
const EPSILON: f64 = 1e-6;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Warning,
    Critical,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QuotaWindowKind {
    #[serde(rename = "5h")]
    FiveHour,
    #[serde(rename = "weekly")]
    Weekly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuotaAlertItem {
    pub id: String,
    pub group_name: String,
    pub group_short_name: String,
    pub window: QuotaWindowKind,
    pub remaining_percent: f64,
    pub threshold_percent: u32,
    pub severity: AlertSeverity,
    pub resets_in: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuotaAlertPayload {
    #[serde(default)]
    pub seq: u64,
    pub items: Vec<QuotaAlertItem>,
    pub language: String,
    pub is_test: bool,
    pub triggered_at: String,
}

/// Sanitize user-configured thresholds: keep values in 1..=50, sort descending, deduplicate.
/// Falls back to `[10, 5]` if empty.
pub fn sanitize_thresholds(raw: Vec<u32>) -> Vec<u32> {
    let mut clean: Vec<u32> = raw
        .into_iter()
        .filter(|&t| (MIN_ALERT_THRESHOLD..=MAX_ALERT_THRESHOLD).contains(&t))
        .collect();
    clean.sort_unstable_by(|a, b| b.cmp(a));
    clean.dedup();
    if clean.is_empty() {
        return DEFAULT_ALERT_THRESHOLDS.to_vec();
    }
    clean
}

pub fn short_group_name(name: &str) -> String {
    let upper = name.to_ascii_uppercase();
    if upper.contains("GEMINI") {
        return "Gemini".to_string();
    }
    if upper.contains("CLAUDE") {
        return "Claude & GPT".to_string();
    }
    let trimmed = name.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() > 7 && bytes[bytes.len() - 7..].eq_ignore_ascii_case(b" MODELS") {
        trimmed[..bytes.len() - 7].trim().to_string()
    } else {
        trimmed.to_string()
    }
}

fn lowest_breached_threshold(remaining_percent: f64, thresholds: &[u32]) -> Option<u32> {
    thresholds
        .iter()
        .copied()
        .filter(|&t| remaining_percent <= f64::from(t) + EPSILON)
        .min()
}

fn classify_severity(remaining_percent: f64, matched_threshold: u32) -> AlertSeverity {
    if matched_threshold <= 5 || remaining_percent <= 5.0 + EPSILON {
        AlertSeverity::Critical
    } else {
        AlertSeverity::Warning
    }
}

#[derive(Debug, Default)]
pub struct AlertTracker {
    /// Tracks the lowest (most severe) threshold already notified for each (group, window)
    /// during the current low-quota episode. Cleared automatically once remaining recovers.
    notified_tier: HashMap<(String, QuotaWindowKind), u32>,
    test_cycle: usize,
}

impl AlertTracker {
    pub fn reset(&mut self) {
        self.notified_tier.clear();
    }

    /// Evaluate a fresh live quota snapshot against configured thresholds.
    ///
    /// Rules:
    /// - Fires when a window drops to or below a configured threshold for the first time.
    /// - Re-fires when it escalates to a lower (more severe) threshold (e.g. 10% -> 5%).
    /// - Suppresses duplicate notifications at the same or milder tier across repeated polls.
    /// - Automatically re-arms once remaining quota recovers above all configured thresholds.
    pub fn evaluate(
        &mut self,
        snapshot: &QuotaSnapshot,
        enabled: bool,
        thresholds: &[u32],
    ) -> Vec<QuotaAlertItem> {
        if !enabled || thresholds.is_empty() {
            return Vec::new();
        }

        let mut active_keys: HashSet<(String, QuotaWindowKind)> = HashSet::new();
        let mut triggered: Vec<QuotaAlertItem> = Vec::new();

        for group in &snapshot.groups {
            let windows: [(QuotaWindowKind, Option<&QuotaWindow>); 2] = [
                (QuotaWindowKind::FiveHour, group.five_hour.as_ref()),
                (QuotaWindowKind::Weekly, group.weekly.as_ref()),
            ];

            for (kind, maybe_win) in windows {
                let Some(win) = maybe_win else {
                    continue;
                };
                let key = (group.name.clone(), kind);
                active_keys.insert(key.clone());

                let remaining = win.remaining_percent.clamp(0.0, 100.0);
                let Some(matched) = lowest_breached_threshold(remaining, thresholds) else {
                    // Recovered above all configured thresholds -> re-arm for future drops.
                    self.notified_tier.remove(&key);
                    continue;
                };

                let should_notify = match self.notified_tier.get(&key).copied() {
                    None => true,
                    Some(prev_threshold) => matched < prev_threshold,
                };

                if should_notify {
                    self.notified_tier.insert(key, matched);
                    let severity = classify_severity(remaining, matched);
                    let kind_slug = match kind {
                        QuotaWindowKind::FiveHour => "5h",
                        QuotaWindowKind::Weekly => "weekly",
                    };
                    triggered.push(QuotaAlertItem {
                        id: format!(
                            "{}-{}-{}-{}",
                            short_group_name(&group.name)
                                .to_ascii_lowercase()
                                .replace(' ', "-"),
                            kind_slug,
                            matched,
                            Utc::now().timestamp_millis()
                        ),
                        group_name: group.name.clone(),
                        group_short_name: short_group_name(&group.name),
                        window: kind,
                        remaining_percent: remaining,
                        threshold_percent: matched,
                        severity,
                        resets_in: win.resets_in.clone(),
                    });
                }
            }
        }

        self.notified_tier.retain(|k, _| active_keys.contains(k));

        triggered.sort_by(|a, b| {
            let sev_rank = |s: AlertSeverity| match s {
                AlertSeverity::Critical => 0u8,
                AlertSeverity::Warning => 1u8,
            };
            sev_rank(a.severity)
                .cmp(&sev_rank(b.severity))
                .then_with(|| {
                    a.remaining_percent
                        .partial_cmp(&b.remaining_percent)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });

        triggered
    }

    /// Build a realistic preview alert cycling across the user's configured thresholds.
    pub fn build_test_payload(&mut self, thresholds: &[u32], language: &str) -> QuotaAlertPayload {
        let mut sorted = sanitize_thresholds(thresholds.to_vec());
        // Sort descending (e.g. [10, 5]) so first click previews warning, second previews critical.
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        let idx = self.test_cycle % sorted.len();
        self.test_cycle = self.test_cycle.wrapping_add(1);
        let threshold = sorted[idx];
        let remaining = if threshold <= 5 {
            (f64::from(threshold) - 1.2).max(1.0)
        } else {
            (f64::from(threshold) - 1.6).max(1.0)
        };
        let remaining_rounded = (remaining * 10.0).round() / 10.0;
        let severity = classify_severity(remaining_rounded, threshold);

        QuotaAlertPayload {
            seq: 0,
            items: vec![QuotaAlertItem {
                id: format!("test-{threshold}-{}", Utc::now().timestamp_millis()),
                group_name: "GEMINI MODELS".to_string(),
                group_short_name: "Gemini".to_string(),
                window: QuotaWindowKind::FiveHour,
                remaining_percent: remaining_rounded,
                threshold_percent: threshold,
                severity,
                resets_in: Some("1h 42m".to_string()),
            }],
            language: language.to_string(),
            is_test: true,
            triggered_at: Utc::now().to_rfc3339(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pty_quota::QuotaGroup;

    fn make_snapshot(gemini_5h: f64, gemini_wk: f64) -> QuotaSnapshot {
        QuotaSnapshot {
            source: "official_agy_cli_usage".to_string(),
            agy_binary: "/usr/local/bin/agy".to_string(),
            cli_version: Some("1.5.21".to_string()),
            account: Some("dev@example.com".to_string()),
            plan: Some("Google AI Ultra".to_string()),
            fetched_at: Utc::now().to_rfc3339(),
            cached: false,
            groups: vec![QuotaGroup {
                name: "GEMINI MODELS".to_string(),
                models: vec!["gemini-2.5-pro".to_string()],
                five_hour: Some(QuotaWindow {
                    remaining_percent: gemini_5h,
                    used_percent: 100.0 - gemini_5h,
                    status_text: "Refreshes in 2h 10m".to_string(),
                    resets_in: Some("2h 10m".to_string()),
                }),
                weekly: Some(QuotaWindow {
                    remaining_percent: gemini_wk,
                    used_percent: 100.0 - gemini_wk,
                    status_text: "Refreshes in 3d".to_string(),
                    resets_in: Some("3d".to_string()),
                }),
            }],
        }
    }

    #[test]
    fn sanitize_thresholds_dedups_clamps_and_falls_back() {
        assert_eq!(sanitize_thresholds(vec![5, 10, 10, 0, 99, 20]), vec![20, 10, 5]);
        assert_eq!(sanitize_thresholds(vec![]), vec![10, 5]);
        assert_eq!(sanitize_thresholds(vec![0, 100]), vec![10, 5]);
    }

    #[test]
    fn fires_warning_then_escalates_to_critical_and_rearms_after_recovery() {
        let mut tracker = AlertTracker::default();
        let thresholds = vec![10, 5];

        // Healthy: no alert
        assert!(tracker
            .evaluate(&make_snapshot(42.0, 80.0), true, &thresholds)
            .is_empty());

        // Drops below 10%: fires warning once
        let first = tracker.evaluate(&make_snapshot(9.2, 80.0), true, &thresholds);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].threshold_percent, 10);
        assert_eq!(first[0].severity, AlertSeverity::Warning);
        assert_eq!(first[0].group_short_name, "Gemini");

        // Stays in 10% tier: suppressed
        assert!(tracker
            .evaluate(&make_snapshot(7.4, 80.0), true, &thresholds)
            .is_empty());

        // Escalates to <= 5%: fires critical once
        let second = tracker.evaluate(&make_snapshot(4.5, 80.0), true, &thresholds);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].threshold_percent, 5);
        assert_eq!(second[0].severity, AlertSeverity::Critical);

        // Stays in 5% tier: suppressed
        assert!(tracker
            .evaluate(&make_snapshot(2.0, 80.0), true, &thresholds)
            .is_empty());

        // Recovers above 10% after quota reset: silent & re-arms
        assert!(tracker
            .evaluate(&make_snapshot(100.0, 80.0), true, &thresholds)
            .is_empty());

        // Drops below 10% again: fires again
        let rearmed = tracker.evaluate(&make_snapshot(8.0, 80.0), true, &thresholds);
        assert_eq!(rearmed.len(), 1);
        assert_eq!(rearmed[0].threshold_percent, 10);
    }

    #[test]
    fn disabled_alerts_never_fire() {
        let mut tracker = AlertTracker::default();
        assert!(tracker
            .evaluate(&make_snapshot(2.0, 3.0), false, &[10, 5])
            .is_empty());
    }

    #[test]
    fn sorts_critical_before_warning() {
        let mut tracker = AlertTracker::default();
        let items = tracker.evaluate(&make_snapshot(8.0, 3.5), true, &[10, 5]);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].window, QuotaWindowKind::Weekly);
        assert_eq!(items[0].severity, AlertSeverity::Critical);
        assert_eq!(items[1].window, QuotaWindowKind::FiveHour);
        assert_eq!(items[1].severity, AlertSeverity::Warning);
    }

    #[test]
    fn test_payload_cycles_through_thresholds() {
        let mut tracker = AlertTracker::default();
        let p1 = tracker.build_test_payload(&[10, 5], "zh");
        let p2 = tracker.build_test_payload(&[10, 5], "zh");
        assert!(p1.is_test);
        assert_eq!(p1.items[0].threshold_percent, 10);
        assert_eq!(p1.items[0].severity, AlertSeverity::Warning);
        assert_eq!(p2.items[0].threshold_percent, 5);
        assert_eq!(p2.items[0].severity, AlertSeverity::Critical);
    }

    #[test]
    fn short_group_name_handles_multibyte_utf8_without_panic() {
        assert_eq!(short_group_name("测试模型分组"), "测试模型分组");
        assert_eq!(short_group_name("测试分组 MODELS"), "测试分组");
        assert_eq!(short_group_name("GEMINI MODELS"), "Gemini");
        assert_eq!(short_group_name("CLAUDE AND GPT MODELS"), "Claude & GPT");
        assert_eq!(short_group_name("CUSTOM MODELS"), "CUSTOM");
    }
}
