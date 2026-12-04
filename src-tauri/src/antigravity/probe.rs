use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use tokio::{task::JoinSet, time};

use super::{
    discovery::{LocalServer, discover},
    usage::{AntigravityUsage, merge_missing_families, parse_legacy, parse_summary},
};

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const RPC_PATH: &str = "exa.language_server_pb.LanguageServerService";

/// All URLs are constructed here from an owned process's numeric listening
/// port and the literal loopback address. This client cannot follow a redirect,
/// use a proxy, or send a local CSRF token to an external host.
fn client() -> Result<Client, ()> {
    Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_millis(600))
        .timeout(Duration::from_secs(2))
        .pool_max_idle_per_host(0)
        // Antigravity's local HTTPS server uses a self-signed certificate.
        // This client is private and only receives hard-coded 127.0.0.1 URLs.
        .tls_danger_accept_invalid_certs(true)
        .build()
        .map_err(|_| ())
}

enum RpcResult {
    Data(Value),
    Unsupported,
    Failed,
}

async fn rpc(
    client: &Client,
    port: u16,
    secure: bool,
    token: Option<&str>,
    method: &str,
) -> RpcResult {
    let scheme = if secure { "https" } else { "http" };
    let url = format!("{scheme}://127.0.0.1:{port}/{RPC_PATH}/{method}");
    let body = if method == "RetrieveUserQuotaSummary" {
        json!({"request": {}, "forceRefresh": false})
    } else {
        json!({"metadata": {"ideName": "antigravity", "extensionName": "antigravity", "locale": "en"}})
    };
    let mut request = client
        .post(url)
        .header("Connect-Protocol-Version", "1")
        .header("Content-Type", "application/json")
        .json(&body);
    if let Some(token) = token {
        let Ok(mut header) = reqwest::header::HeaderValue::from_str(token) else {
            return RpcResult::Failed;
        };
        header.set_sensitive(true);
        request = request.header("X-Codeium-Csrf-Token", header);
    }
    // Raw network/JSON errors can contain URLs, headers or response fragments.
    // They intentionally never reach logging or the serializable UI state.
    let Ok(mut response) = request.send().await else {
        return RpcResult::Failed;
    };
    if matches!(
        response.status(),
        StatusCode::NOT_FOUND | StatusCode::NOT_IMPLEMENTED
    ) || (response.status() == StatusCode::UNAUTHORIZED && token.is_none())
    {
        return RpcResult::Unsupported;
    }
    if !response.status().is_success() {
        return RpcResult::Failed;
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_RESPONSE_BYTES as u64)
    {
        return RpcResult::Failed;
    }
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) if body.len() + chunk.len() <= MAX_RESPONSE_BYTES => {
                body.extend_from_slice(&chunk)
            }
            Ok(None) => break,
            _ => return RpcResult::Failed,
        }
    }
    match serde_json::from_slice(&body) {
        Ok(value) => RpcResult::Data(value),
        Err(_) => RpcResult::Failed,
    }
}

struct CandidateResult {
    snapshot: Option<AntigravityUsage>,
    quality: u8,
    responded: bool,
    recognized: bool,
}

async fn read_port(
    client: Client,
    port: u16,
    token: Option<String>,
    prefer_https: bool,
) -> CandidateResult {
    let mut result = CandidateResult {
        snapshot: None,
        quality: 0,
        responded: false,
        recognized: false,
    };
    for secure in if prefer_https {
        [true, false]
    } else {
        [false, true]
    } {
        let summary = rpc(
            &client,
            port,
            secure,
            token.as_deref(),
            "RetrieveUserQuotaSummary",
        )
        .await;
        let summary_rows = match summary {
            RpcResult::Data(value) => {
                result.responded = true;
                let rows = parse_summary(&value);
                result.recognized |= rows.is_some();
                rows.filter(|rows| !rows.is_empty())
            }
            RpcResult::Unsupported => {
                result.responded = true;
                None
            }
            RpcResult::Failed => None,
        };
        let user_status = rpc(&client, port, secure, token.as_deref(), "GetUserStatus").await;
        let legacy_rows = match &user_status {
            RpcResult::Data(value) => {
                result.responded = true;
                let rows = parse_legacy(value);
                result.recognized |= rows.is_some();
                rows.filter(|rows| !rows.is_empty())
            }
            RpcResult::Unsupported => {
                result.responded = true;
                None
            }
            RpcResult::Failed => None,
        };
        let identity = match &user_status {
            RpcResult::Data(value) => Some(value),
            _ => None,
        };
        if let Some(mut rows) = summary_rows {
            if let Some(legacy) = &legacy_rows {
                merge_missing_families(&mut rows, legacy);
            }
            let quality = if rows.iter().any(|q| q.remaining_percent.is_some()) {
                3
            } else {
                1
            };
            if result.snapshot.is_none() || quality > result.quality {
                result.snapshot = Some(AntigravityUsage::from_quotas(rows, identity));
                result.quality = quality;
            }
        }
        if let Some(rows) = legacy_rows {
            let quality = if rows.iter().any(|q| q.remaining_percent.is_some()) {
                2
            } else {
                1
            };
            if result.snapshot.is_none() || quality > result.quality {
                result.snapshot = Some(AntigravityUsage::from_quotas(rows, identity));
                result.quality = quality;
            }
        }
        if result.snapshot.is_some() {
            break;
        }
    }
    result
}

async fn read_servers(servers: Vec<LocalServer>) -> AntigravityUsage {
    let Ok(client) = client() else {
        return AntigravityUsage::unavailable("probeFailed");
    };
    let mut tasks = JoinSet::new();
    let mut candidate_index = 0usize;
    for server in servers {
        for port in server.ports.into_iter().take(8) {
            let client = client.clone();
            let token = server.csrf_token.clone();
            let prefer_https = server.https_port == Some(port);
            let index = candidate_index;
            candidate_index += 1;
            tasks.spawn(async move { (index, read_port(client, port, token, prefer_https).await) });
        }
    }
    let mut best = None;
    let mut quality = 0;
    let mut best_index = usize::MAX;
    let mut responded = false;
    let mut recognized = false;
    while let Some(result) = tasks.join_next().await {
        let Ok((index, result)) = result else {
            continue;
        };
        responded |= result.responded;
        recognized |= result.recognized;
        if let Some(snapshot) = result.snapshot {
            if best.is_none()
                || result.quality > quality
                || (result.quality == quality && index < best_index)
            {
                best = Some(snapshot);
                quality = result.quality;
                best_index = index;
            }
        }
    }
    best.unwrap_or_else(|| {
        AntigravityUsage::unavailable(if recognized {
            "noQuota"
        } else if responded {
            "unsupportedVersion"
        } else {
            "connectionFailed"
        })
    })
}

pub async fn probe() -> AntigravityUsage {
    let local = match discover().await {
        Ok(servers) if servers.is_empty() => AntigravityUsage::unavailable("notRunning"),
        Ok(servers) => match time::timeout(Duration::from_secs(10), read_servers(servers)).await {
            Ok(snapshot) => snapshot,
            Err(_) => AntigravityUsage::unavailable("connectionFailed"),
        },
        Err(()) => AntigravityUsage::unavailable("probeFailed"),
    };
    if local.status == "available"
        && local
            .quotas
            .iter()
            .any(|row| row.remaining_percent.is_some())
    {
        return local;
    }
    super::cli::probe_cli().await.unwrap_or(local)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    // Use actual loopback HTTP so tests cover headers, fallback, parsing and
    // transport without touching an Antigravity instance or account.
    fn mock_server(
        responses: Vec<(&'static str, &'static str)>,
    ) -> (u16, std::thread::JoinHandle<()>) {
        mock_server_with_delay(responses, Duration::ZERO)
    }

    fn mock_server_with_delay(
        responses: Vec<(&'static str, &'static str)>,
        delay: Duration,
    ) -> (u16, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let thread = std::thread::spawn(move || {
            for (expected_method, body) in responses {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                let mut request = Vec::new();
                loop {
                    let mut bytes = [0; 4096];
                    let length = socket.read(&mut bytes).unwrap();
                    request.extend_from_slice(&bytes[..length]);
                    if length == 0 || request.windows(4).any(|p| p == b"\r\n\r\n") {
                        break;
                    }
                }
                let request = String::from_utf8_lossy(&request).to_lowercase();
                assert!(request.contains(&expected_method.to_lowercase()));
                assert!(request.contains("x-codeium-csrf-token: fixture-token"));
                assert!(request.contains("connect-protocol-version: 1"));
                std::thread::sleep(delay);
                let status = if body == "404" {
                    "404 Not Found"
                } else {
                    "200 OK"
                };
                write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
            }
        });
        (port, thread)
    }

    #[tokio::test]
    async fn local_transport_prefers_summary_and_masks_identity() {
        let (port, thread) = mock_server(vec![
            (
                "RetrieveUserQuotaSummary",
                r#"{"groups":[{"displayName":"Gemini","buckets":[{"bucketId":"session","displayName":"Session","remaining":{"remainingFraction":0.25}}]}]}"#,
            ),
            (
                "GetUserStatus",
                r#"{"userStatus":{"email":"user@example.com","cascadeModelConfigData":{"clientModelConfigs":[{"label":"Old model","quotaInfo":{"remainingFraction":0.8}}]}}}"#,
            ),
        ]);
        let snapshot = read_servers(vec![LocalServer {
            ports: vec![port],
            csrf_token: Some("fixture-token".into()),
            https_port: None,
        }])
        .await;
        thread.join().unwrap();
        assert_eq!(snapshot.status, "available");
        assert_eq!(snapshot.quotas[0].remaining_percent, Some(25.0));
        assert_eq!(snapshot.account_label.as_deref(), Some("u***@example.com"));
    }

    #[tokio::test]
    async fn legacy_fallback_does_not_reuse_summary_or_other_account() {
        let (port, thread) = mock_server(vec![
            ("RetrieveUserQuotaSummary", "404"),
            (
                "GetUserStatus",
                r#"{"userStatus":{"email":"second@example.com","cascadeModelConfigData":{"clientModelConfigs":[{"label":"Gemini Pro","quotaInfo":{"remainingFraction":0}}]}}}"#,
            ),
        ]);
        let snapshot = read_servers(vec![LocalServer {
            ports: vec![port],
            csrf_token: Some("fixture-token".into()),
            https_port: None,
        }])
        .await;
        thread.join().unwrap();
        assert_eq!(snapshot.quotas[0].remaining_percent, Some(0.0));
        assert_eq!(snapshot.account_label.as_deref(), Some("s***@example.com"));
        let unavailable = AntigravityUsage::unavailable("connectionFailed");
        assert!(unavailable.account_label.is_none());
        assert!(unavailable.quotas.is_empty());
    }

    #[tokio::test]
    async fn equal_quality_instances_use_discovery_order_not_network_speed() {
        const SUMMARY: &str = r#"{"groups":[{"displayName":"Gemini","buckets":[{"bucketId":"session","remaining":{"remainingFraction":0.25}}]}]}"#;
        const FIRST: &str = r#"{"userStatus":{"email":"first@example.com"}}"#;
        const SECOND: &str = r#"{"userStatus":{"email":"second@example.com"}}"#;
        let (first_port, first_thread) = mock_server_with_delay(
            vec![
                ("RetrieveUserQuotaSummary", SUMMARY),
                ("GetUserStatus", FIRST),
            ],
            Duration::from_millis(30),
        );
        let (second_port, second_thread) = mock_server(vec![
            ("RetrieveUserQuotaSummary", SUMMARY),
            ("GetUserStatus", SECOND),
        ]);
        let snapshot = read_servers(vec![
            LocalServer {
                ports: vec![first_port],
                csrf_token: Some("fixture-token".into()),
                https_port: None,
            },
            LocalServer {
                ports: vec![second_port],
                csrf_token: Some("fixture-token".into()),
                https_port: None,
            },
        ])
        .await;
        first_thread.join().unwrap();
        second_thread.join().unwrap();
        assert_eq!(snapshot.account_label.as_deref(), Some("f***@example.com"));
    }

    #[tokio::test]
    #[ignore = "Read-only integration check; requires a running local Antigravity instance"]
    async fn live_probe_reports_only_sanitized_state() {
        let snapshot = probe().await;
        println!(
            "status={} code={} rows={} known={}",
            snapshot.status,
            snapshot.error_code.as_deref().unwrap_or("none"),
            snapshot.quotas.len(),
            snapshot
                .quotas
                .iter()
                .filter(|q| q.remaining_percent.is_some())
                .count()
        );
        assert_eq!(snapshot.status, "available");
        assert!(!snapshot.quotas.is_empty());
    }
}
