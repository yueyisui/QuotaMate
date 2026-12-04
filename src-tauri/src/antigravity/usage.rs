use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelQuota {
    pub model_id: String,
    pub model_label: String,
    #[serde(default)]
    pub window_minutes: Option<i64>,
    pub remaining_percent: Option<f64>,
    pub reset_at: Option<i64>,
    pub reset_description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityUsage {
    pub quotas: Vec<ModelQuota>,
    pub account_label: Option<String>,
    pub plan_type: Option<String>,
    pub last_updated: Option<i64>,
    pub status: String,
    pub error_code: Option<String>,
    pub error: Option<String>,
}

impl AntigravityUsage {
    pub fn connecting() -> Self {
        Self {
            quotas: Vec::new(),
            account_label: None,
            plan_type: None,
            last_updated: None,
            status: "connecting".into(),
            error_code: None,
            error: None,
        }
    }

    pub fn disabled() -> Self {
        Self {
            status: "disabled".into(),
            ..Self::connecting()
        }
    }

    pub(super) fn unavailable(code: &str) -> Self {
        let message = match code {
            "notRunning" => "Open Antigravity and sign in to view its quota.",
            "noQuota" => "Antigravity did not return any usable quota values.",
            "unsupportedVersion" => {
                "This Antigravity version does not expose a supported quota response."
            }
            "probeFailed" => "Unable to discover the local Antigravity service.",
            _ => "Unable to connect to the local Antigravity service.",
        };
        Self {
            status: "unavailable".into(),
            error_code: Some(code.into()),
            error: Some(message.into()),
            last_updated: Some(Utc::now().timestamp()),
            ..Self::connecting()
        }
    }

    pub(super) fn from_quotas(quotas: Vec<ModelQuota>, identity: Option<&Value>) -> Self {
        let user = identity.and_then(|v| v.get("userStatus"));
        Self {
            quotas,
            account_label: user
                .and_then(|v| text(v, "email"))
                .map(|email| mask_email(&email)),
            plan_type: user.and_then(|v| {
                v.pointer("/planStatus/planInfo/planName")
                    .or_else(|| v.pointer("/planStatus/planInfo/displayName"))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            }),
            last_updated: Some(Utc::now().timestamp()),
            status: "available".into(),
            error_code: None,
            error: None,
        }
    }
}

fn mask_email(email: &str) -> String {
    match email.rsplit_once('@') {
        Some((local, domain)) if !domain.is_empty() => {
            format!("{}***@{}", local.chars().next().unwrap_or('*'), domain)
        }
        _ => "***".into(),
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)?
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn fraction(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .map(|v| v * 100.0)
}

fn timestamp(value: Option<&Value>) -> Option<i64> {
    let value = value?;
    let numeric = value
        .as_i64()
        .or_else(|| value.as_str().and_then(|v| v.parse().ok()));
    if let Some(seconds) = numeric {
        // Seconds are the public UI contract; accept explicitly returned epoch
        // milliseconds too, without guessing a cycle from the timestamp.
        return Some(if seconds > 100_000_000_000 {
            seconds / 1000
        } else {
            seconds
        });
    }
    if let Some(seconds) = value
        .get("seconds")
        .and_then(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()))
    {
        return Some(seconds);
    }
    DateTime::parse_from_rfc3339(value.as_str()?)
        .ok()
        .map(|v| v.timestamp())
}

/// Only explicit cadence metadata establishes a five-hour or weekly window.
/// Reset timestamps and plan names do not describe a window's duration.
fn window_minutes(value: Option<&Value>) -> Option<i64> {
    let value = value?;
    if let Some(name) = value.as_str() {
        let normalized: String = name
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .flat_map(char::to_lowercase)
            .collect();
        return match normalized.as_str() {
            "5h"
            | "5hour"
            | "5hours"
            | "fivehour"
            | "fivehours"
            | "fivehourwindow"
            | "session"
            | "pt5h"
            | "quotawindow5h"
            | "quotawindowfivehours" => Some(300),
            "weekly" | "week" | "1week" | "oneweek" | "7d" | "p7d" | "weeklywindow"
            | "quotawindowweekly" => Some(10_080),
            _ => None,
        };
    }
    for key in ["windowMinutes", "durationMinutes", "minutes"] {
        if let Some(minutes) = value.get(key).and_then(Value::as_i64)
            && matches!(minutes, 300 | 10_080)
        {
            return Some(minutes);
        }
    }
    for key in ["durationSeconds", "seconds"] {
        if let Some(seconds) = value.get(key).and_then(Value::as_i64) {
            match seconds {
                18_000 => return Some(300),
                604_800 => return Some(10_080),
                _ => {}
            }
        }
    }
    for key in ["kind", "type", "cadence"] {
        if let Some(name) = value.get(key).filter(|v| v.is_string()) {
            return window_minutes(Some(name));
        }
    }
    None
}

/// Summary buckets carry their own labels and IDs. Never infer a weekly or
/// five-hour bucket from a model name or a reset timestamp alone.
pub(super) fn parse_summary(value: &Value) -> Option<Vec<ModelQuota>> {
    let groups = value
        .get("groups")
        .or_else(|| value.pointer("/response/groups"))
        .or_else(|| value.pointer("/quotaSummary/groups"))
        .or_else(|| value.pointer("/userQuotaSummary/groups"))?
        .as_array()?;
    let mut rows = Vec::new();
    for (group_index, group) in groups.iter().enumerate() {
        let Some(buckets) = group.get("buckets").and_then(Value::as_array) else {
            continue;
        };
        let group_label = text(group, "displayName").or_else(|| text(group, "name"));
        let group_id = text(group, "groupId").unwrap_or_else(|| format!("group-{group_index}"));
        for (index, bucket) in buckets.iter().enumerate() {
            let id = text(bucket, "bucketId")
                .or_else(|| text(bucket, "id"))
                .unwrap_or_else(|| format!("{group_id}/bucket-{index}"));
            let label = text(bucket, "displayName")
                .or_else(|| text(bucket, "name"))
                .unwrap_or_else(|| id.clone());
            let remaining = bucket.get("remaining").unwrap_or(bucket);
            let disabled = bucket
                .get("disabled")
                .or_else(|| remaining.get("disabled"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let remaining_percent = if disabled {
                None
            } else {
                fraction(
                    remaining
                        .get("remainingFraction")
                        .or_else(|| remaining.get("remaining_fraction")),
                )
            };
            let reset_at = timestamp(
                bucket
                    .get("resetTime")
                    .or_else(|| bucket.get("resetAt"))
                    .or_else(|| remaining.get("resetTime"))
                    .or_else(|| remaining.get("reset_time")),
            );
            rows.push(ModelQuota {
                model_id: format!("{group_id}/{id}"),
                model_label: match &group_label {
                    Some(group) if !label.to_lowercase().contains(&group.to_lowercase()) => {
                        format!("{group} · {label}")
                    }
                    _ => label,
                },
                window_minutes: window_minutes(bucket.get("window")),
                remaining_percent,
                reset_at,
                reset_description: text(bucket, "description"),
            });
        }
    }
    Some(rows)
}

pub(super) fn parse_legacy(value: &Value) -> Option<Vec<ModelQuota>> {
    let models = value
        .pointer("/userStatus/cascadeModelConfigData/clientModelConfigs")
        .or_else(|| value.get("clientModelConfigs"))?
        .as_array()?;
    let mut rows = Vec::new();
    for (index, model) in models.iter().enumerate() {
        let Some(quota) = model.get("quotaInfo").filter(|v| v.is_object()) else {
            continue;
        };
        let label = text(model, "label")
            .or_else(|| text(model, "displayName"))
            .unwrap_or_else(|| format!("Model {}", index + 1));
        let id = model
            .pointer("/modelOrAlias/model")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| text(model, "modelId"))
            .unwrap_or_else(|| label.clone());
        // An absent proto field has ambiguous semantics across versions. Keep
        // it unknown, including reset-only rows, instead of fabricating 0/100%.
        rows.push(ModelQuota {
            model_id: id,
            model_label: label,
            window_minutes: None,
            remaining_percent: fraction(quota.get("remainingFraction")),
            reset_at: timestamp(quota.get("resetTime")),
            reset_description: text(quota, "description"),
        });
    }
    Some(rows)
}

fn family(row: &ModelQuota) -> Option<&'static str> {
    let label = format!("{} {}", row.model_id, row.model_label).to_ascii_lowercase();
    if label.contains("gemini") {
        Some("gemini")
    } else if label.contains("claude") || label.contains("gpt") {
        Some("claude-gpt")
    } else {
        None
    }
}

/// Some versions return only third-party summary buckets. Preserve those real
/// buckets, adding model rows only for a family with no measured summary data.
pub(super) fn merge_missing_families(summary: &mut Vec<ModelQuota>, legacy: &[ModelQuota]) {
    let measured_families: Vec<_> = summary
        .iter()
        .filter(|row| row.remaining_percent.is_some())
        .filter_map(family)
        .collect();
    for row in legacy {
        let Some(row_family) = family(row) else {
            continue;
        };
        if measured_families.contains(&row_family)
            || summary
                .iter()
                .any(|existing| existing.model_id == row.model_id)
        {
            continue;
        }
        summary.push(row.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn summary_keeps_separate_buckets_and_zero() {
        let rows = parse_summary(&json!({"groups":[{"displayName":"Gemini Models","groupId":"gemini","buckets":[
            {"bucketId":"session","displayName":"5 hour","remaining":{"remainingFraction":0.0},"resetTime":"2026-12-03T04:00:00Z"},
            {"bucketId":"weekly","displayName":"Weekly","remaining":{"remainingFraction":0.745},"description":"Refreshes next Thursday"}
        ]}]})).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].remaining_percent, Some(0.0));
        assert_eq!(rows[1].remaining_percent, Some(74.5));
        assert_eq!(rows[0].reset_at, Some(1796270400));
        assert!(rows[1].reset_at.is_none());
    }

    #[test]
    fn unknown_and_disabled_are_not_full_or_empty() {
        let rows = parse_summary(&json!({"groups":[{"buckets":[
            {"bucketId":"unknown","remaining":{},"resetTime":1796270400},
            {"bucketId":"disabled","disabled":true,"remaining":{"remainingFraction":1}},
            {"bucketId":"invalid","remaining":{"remainingFraction":1.5}}
        ]}]}))
        .unwrap();
        assert!(rows.iter().all(|q| q.remaining_percent.is_none()));
        assert_eq!(rows[0].reset_at, Some(1796270400));
    }

    #[test]
    fn legacy_uses_real_labels_and_preserves_reset_only_models() {
        let source = json!({"userStatus":{"email":"test@example.com","planStatus":{"planInfo":{"planName":"Pro"}},
        "cascadeModelConfigData":{"clientModelConfigs":[
            {"label":"Gemini Pro","modelOrAlias":{"model":"gemini-pro"},"quotaInfo":{"remainingFraction":0.8}},
            {"label":"Claude","quotaInfo":{"resetTime":"2026-12-03T04:00:00Z"}},
            {"label":"No quota"}
        ]}}});
        let rows = parse_legacy(&source).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].model_label, "Gemini Pro");
        assert_eq!(rows[0].remaining_percent, Some(80.0));
        assert_eq!(rows[1].remaining_percent, None);
        let usage = AntigravityUsage::from_quotas(rows, Some(&source));
        assert_eq!(usage.account_label.as_deref(), Some("t***@example.com"));
        assert_eq!(usage.plan_type.as_deref(), Some("Pro"));
    }

    #[test]
    fn accepts_explicit_timestamp_formats_without_inventing_resets() {
        assert_eq!(timestamp(Some(&json!("1796270400"))), Some(1796270400));
        assert_eq!(
            timestamp(Some(&json!({"seconds":"1796270400","nanos":0}))),
            Some(1796270400)
        );
        assert_eq!(timestamp(Some(&json!(1796270400000_i64))), Some(1796270400));
        assert_eq!(timestamp(Some(&json!("unknown"))), None);
        assert_eq!(parse_summary(&json!({"unexpected":true})), None);
        assert_eq!(parse_legacy(&json!({"unexpected":true})), None);
    }

    #[test]
    fn cadence_only_comes_from_explicit_summary_metadata() {
        for (value, expected) in [
            (json!("5h"), Some(300)),
            (json!("FIVE_HOUR"), Some(300)),
            (json!("session"), Some(300)),
            (json!("weekly"), Some(10_080)),
            (json!({"durationMinutes": 300}), Some(300)),
            (json!({"durationSeconds": 604_800}), Some(10_080)),
            (json!({"type": "WEEKLY"}), Some(10_080)),
            (json!("daily"), None),
            (json!(1), None),
            (json!({"resetTime": "2026-12-03T04:00:00Z"}), None),
        ] {
            assert_eq!(window_minutes(Some(&value)), expected);
        }
        let rows = parse_summary(
            &json!({"groups":[{"displayName":"Gemini Models", "buckets":[
                {"bucketId":"gemini-session","window":"5h","remainingFraction":0.5},
                {"bucketId":"gemini-weekly","window":"weekly","remainingFraction":0.25},
                {"bucketId":"unknown","resetTime":"2026-12-03T04:00:00Z"}
            ]}]}),
        )
        .unwrap();
        assert_eq!(rows[0].window_minutes, Some(300));
        assert_eq!(rows[1].window_minutes, Some(10_080));
        assert_eq!(rows[2].window_minutes, None);
        let legacy = parse_legacy(&json!({"clientModelConfigs":[
            {"label":"Gemini Pro","quotaInfo":{"remainingFraction":0.8,"resetTime":"2026-12-03T04:00:00Z"}}
        ]})).unwrap();
        assert_eq!(legacy[0].window_minutes, None);
    }

    #[test]
    fn summary_accepts_connect_response_wrapper() {
        let rows = parse_summary(
            &json!({"response":{"groups":[{"displayName":"Gemini","buckets":[
                {"bucketId":"weekly","displayName":"Weekly","remaining":{"remainingFraction":0.5}}
            ]}]}}),
        )
        .unwrap();
        assert_eq!(rows[0].remaining_percent, Some(50.0));
        assert_eq!(rows[0].model_label, "Gemini · Weekly");
    }

    #[test]
    fn third_party_only_summary_does_not_hide_measured_gemini() {
        let mut summary = parse_summary(
            &json!({"groups":[{"displayName":"Claude and GPT","buckets":[
                {"bucketId":"claude-weekly","remaining":{"remainingFraction":0.6}}
            ]}]}),
        )
        .unwrap();
        let legacy = parse_legacy(&json!({"clientModelConfigs":[
            {"label":"Gemini Pro","quotaInfo":{"remainingFraction":0.4}},
            {"label":"Claude","quotaInfo":{"remainingFraction":0.2}}
        ]}))
        .unwrap();
        merge_missing_families(&mut summary, &legacy);
        assert_eq!(summary.len(), 2);
        assert_eq!(summary[0].remaining_percent, Some(60.0));
        assert_eq!(summary[1].model_label, "Gemini Pro");
        assert_eq!(summary[1].remaining_percent, Some(40.0));
    }

    #[test]
    fn app_237_summary_uses_direct_bucket_fractions() {
        // Schema verified against the real local App 2.37 endpoint; values and
        // text below are synthetic and contain no account or session data.
        let rows = parse_summary(&json!({"response":{"groups":[
            {"displayName":"Gemini Models","description":"Synthetic group","buckets":[
                {"bucketId":"gemini-session","displayName":"Session","window":"5h","remainingFraction":0.37,"resetTime":"2026-12-03T04:00:00Z","description":"Refreshes soon"},
                {"bucketId":"gemini-weekly","displayName":"Weekly","window":"weekly","remainingFraction":0.0}
            ]},
            {"displayName":"Claude and GPT","buckets":[
                {"bucketId":"third-party-session","displayName":"Session","remainingFraction":0.9},
                {"bucketId":"third-party-weekly","displayName":"Weekly","remainingFraction":0.8}
            ]}
        ]}})).unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].remaining_percent, Some(37.0));
        assert_eq!(rows[0].reset_at, Some(1796270400));
        assert_eq!(rows[1].remaining_percent, Some(0.0));
        assert!(rows.iter().all(|row| row.remaining_percent.is_some()));
        assert_ne!(rows[0].model_id, rows[2].model_id);
    }
}
