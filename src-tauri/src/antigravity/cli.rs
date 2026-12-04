//! Optional quota source through the unmodified, already-installed official CLI.
//! Only the dedicated `usage` subcommand introduced in agy 1.5.22 is allowed;
//! this module never sends a prompt or reads the CLI's authentication storage.

use std::{
    collections::HashSet,
    env,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use serde_json::Value;
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    time,
};

use super::usage::{AntigravityUsage, parse_summary};

const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_VERSION_BYTES: usize = 16 * 1024;

/// Failure leaves the existing local-service source free to answer instead.
/// The ten-second budget includes discovery, version checks and the usage call.
pub(super) async fn probe_cli() -> Option<AntigravityUsage> {
    time::timeout(PROBE_TIMEOUT, async {
        let candidates = tokio::task::spawn_blocking(installed_candidates)
            .await
            .ok()?;
        for binary in candidates {
            let Some(version) = run(&binary, &["--version"], MAX_VERSION_BYTES).await else {
                continue;
            };
            if !supports_usage_subcommand(&version) {
                continue;
            }
            let Some(output) = run(&binary, &["usage", "--json"], MAX_RESPONSE_BYTES).await else {
                continue;
            };
            if let Some(snapshot) = parse_cli_response(&output) {
                return Some(snapshot);
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}

fn installed_candidates() -> Vec<PathBuf> {
    let name = if cfg!(windows) { "agy.exe" } else { "agy" };
    let mut candidates = Vec::new();
    if let Some(path) = env::var_os("PATH") {
        // Relative PATH entries would depend on the app's current project.
        candidates.extend(
            env::split_paths(&path)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(name)),
        );
    }
    let home = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    if let Some(home) = home {
        candidates.push(home.join(".local").join("bin").join(name));
        // Also accept a deliberately placed native CLI in this user location;
        // no state or authentication files in the directory are examined.
        candidates.push(
            home.join(".gemini")
                .join("antigravity-cli")
                .join("bin")
                .join(name),
        );
        #[cfg(windows)]
        candidates.push(
            home.join("AppData")
                .join("Local")
                .join("agy")
                .join("bin")
                .join(name),
        );
    }
    #[cfg(windows)]
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        // The official Windows installer's default location.
        candidates.push(PathBuf::from(local).join("agy").join("bin").join(name));
    }
    #[cfg(not(windows))]
    candidates.extend([
        PathBuf::from("/usr/local/bin/agy"),
        PathBuf::from("/opt/homebrew/bin/agy"),
    ]);

    let mut seen = HashSet::new();
    candidates
        .into_iter()
        .filter_map(|path| {
            let path = path.canonicalize().ok()?;
            if !path.is_file() {
                return None;
            }
            let key = if cfg!(windows) {
                path.to_string_lossy().to_lowercase()
            } else {
                path.to_string_lossy().into_owned()
            };
            seen.insert(key).then_some(path)
        })
        .collect()
}

async fn run(binary: &Path, arguments: &[&str], limit: usize) -> Option<Vec<u8>> {
    let mut command = Command::new(binary);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .kill_on_drop(true);
    // Avoid loading workspace customizations from whichever project launched
    // QuotaMate. This does not create or modify a CLI profile or configuration.
    if let Some(home) = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) {
        command.current_dir(home);
    }
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command.spawn().ok()?;
    let output = read_bounded(child.stdout.take()?, limit).await?;
    // Overflow, read failure and timeout all drop the owned child above, so
    // kill_on_drop terminates it without exposing stdout/stderr in an error.
    child.wait().await.ok()?.success().then_some(output)
}

async fn read_bounded(reader: impl AsyncRead + Unpin, limit: usize) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    reader
        .take(limit.checked_add(1)? as u64)
        .read_to_end(&mut output)
        .await
        .ok()?;
    (output.len() <= limit).then_some(output)
}

fn supports_usage_subcommand(output: &[u8]) -> bool {
    let Ok(output) = std::str::from_utf8(output) else {
        return false;
    };
    output.split_whitespace().any(|word| {
        let word = word.trim_matches(|c| matches!(c, '(' | ')' | '"' | '\'' | ',' | ':'));
        let word = word.strip_prefix('v').unwrap_or(word);
        // A prerelease is not proof that the stable subcommand is available.
        let core = word.split_once('+').map_or(word, |(version, _)| version);
        if core.contains('-') {
            return false;
        }
        let mut parts = core.split('.');
        let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next())
        else {
            return false;
        };
        if parts.next().is_some()
            || [major, minor, patch]
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return false;
        }
        match (
            major.parse::<u64>(),
            minor.parse::<u64>(),
            patch.parse::<u64>(),
        ) {
            (Ok(major), Ok(minor), Ok(patch)) => (major, minor, patch) >= (1, 5, 22),
            _ => false,
        }
    })
}

fn parse_cli_response(output: &[u8]) -> Option<AntigravityUsage> {
    if output.len() > MAX_RESPONSE_BYTES {
        return None;
    }
    let value: Value = serde_json::from_slice(output).ok()?;
    if value.get("status").and_then(Value::as_str) != Some("SUCCESS") {
        return None;
    }
    if value
        .pointer("/command/name")
        .and_then(Value::as_str)
        .is_some_and(|name| name != "usage")
    {
        return None;
    }
    let rows = parse_summary(value.pointer("/command/data")?)?;
    // A null-only or disabled-only CLI result must not mask a usable local
    // reading. Preserve unknown rows when at least one real fraction exists.
    if !rows.iter().any(|row| row.remaining_percent.is_some()) {
        return None;
    }
    // The known optional userStatus identity shape is masked by from_quotas.
    // The common CLI envelope has no identity, which correctly stays unknown.
    Some(AntigravityUsage::from_quotas(rows, Some(&value)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn response(buckets: Value) -> Value {
        json!({"status":"SUCCESS", "num_turns":0, "command":{"name":"usage","data":{
            "groups":[{"name":"Gemini Models","buckets":buckets}]
        }}})
    }

    #[test]
    fn only_stable_cli_versions_with_dedicated_usage_are_accepted() {
        for version in [
            "1.5.22",
            "agy version v1.5.23",
            "Antigravity CLI 1.6.0",
            "2.0.0",
            "1.5.22+build42",
        ] {
            assert!(supports_usage_subcommand(version.as_bytes()), "{version}");
        }
        for version in [
            "1.5.21",
            "1.4.99",
            "0.99.0",
            "1.5.22-beta.1",
            "unknown",
            "1.5",
            "1.5.22.1",
        ] {
            assert!(!supports_usage_subcommand(version.as_bytes()), "{version}");
        }
    }

    #[test]
    fn cli_buckets_preserve_zero_null_disabled_and_explicit_reset() {
        let source = response(json!([
            {"id":"gemini-5h","name":"Five Hour Limit Remaining","window":"5h","remaining_fraction":0.0,"reset_time":"2026-12-03T04:00:00Z"},
            {"id":"unknown","remaining_fraction":null,"reset_time":"2026-12-04T04:00:00Z"},
            {"id":"disabled","disabled":true,"remaining_fraction":1.0},
            {"id":"weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":0.375,"description":"Refreshes next Thursday"}
        ]));
        let snapshot = parse_cli_response(&serde_json::to_vec(&source).unwrap()).unwrap();
        assert_eq!(snapshot.status, "available");
        assert_eq!(snapshot.quotas.len(), 4);
        assert_eq!(snapshot.quotas[0].remaining_percent, Some(0.0));
        assert_eq!(snapshot.quotas[0].reset_at, Some(1796270400));
        assert_eq!(snapshot.quotas[1].remaining_percent, None);
        assert_eq!(snapshot.quotas[1].reset_at, Some(1796356800));
        assert_eq!(snapshot.quotas[2].remaining_percent, None);
        assert_eq!(snapshot.quotas[3].remaining_percent, Some(37.5));
        assert!(snapshot.quotas[3].reset_at.is_none());
        assert_eq!(
            snapshot.quotas[3].reset_description.as_deref(),
            Some("Refreshes next Thursday")
        );
        assert!(snapshot.quotas[0].model_label.contains("Gemini Models"));
        assert!(snapshot.account_label.is_none());
    }

    #[test]
    fn empty_unknown_only_or_failed_cli_answers_fall_back() {
        for buckets in [
            json!([]),
            json!([{"id":"unknown","remaining_fraction":null}]),
            json!([{"id":"disabled","disabled":true,"remaining_fraction":1}]),
            json!([{"id":"invalid","remaining_fraction":1.2}]),
        ] {
            assert!(parse_cli_response(&serde_json::to_vec(&response(buckets)).unwrap()).is_none());
        }
        let mut failed = response(json!([{"remaining_fraction":1}]));
        failed["status"] = json!("ERROR");
        assert!(parse_cli_response(&serde_json::to_vec(&failed).unwrap()).is_none());
        assert!(parse_cli_response(br#"{"status":"SUCCESS","response":"100%"}"#).is_none());
        assert!(parse_cli_response(b"not JSON").is_none());
    }

    #[test]
    fn explicitly_returned_identity_uses_existing_masking() {
        let mut source = response(json!([{"id":"gemini-weekly","remaining_fraction":0.8}]));
        source["userStatus"] =
            json!({"email":"someone@example.com","planStatus":{"planInfo":{"planName":"Pro"}}});
        let snapshot = parse_cli_response(&serde_json::to_vec(&source).unwrap()).unwrap();
        assert_eq!(snapshot.account_label.as_deref(), Some("s***@example.com"));
        assert_eq!(snapshot.plan_type.as_deref(), Some("Pro"));
    }

    #[tokio::test]
    async fn stdout_is_bounded_before_json_parsing() {
        assert_eq!(read_bounded(&b"1234"[..], 4).await, Some(b"1234".to_vec()));
        assert!(read_bounded(&b"12345"[..], 4).await.is_none());
        assert!(parse_cli_response(&vec![b' '; MAX_RESPONSE_BYTES + 1]).is_none());
    }
}
