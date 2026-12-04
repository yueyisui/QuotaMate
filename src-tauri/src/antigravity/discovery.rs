use std::{io::Read, process::Stdio, time::Duration};

use tokio::{process::Command, time};

// Do not derive Debug: the local CSRF token is transient authentication data.
pub(super) struct LocalServer {
    pub ports: Vec<u16>,
    pub csrf_token: Option<String>,
    pub https_port: Option<u16>,
}

pub(super) async fn discover() -> Result<Vec<LocalServer>, ()> {
    time::timeout(Duration::from_secs(12), discover_inner())
        .await
        .map_err(|_| ())?
}

async fn output(program: &str, arguments: &[&str]) -> Result<String, ()> {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let result = time::timeout(Duration::from_secs(10), command.output())
        .await
        .map_err(|_| ())?
        .map_err(|_| ())?;
    if !result.status.success() || result.stdout.len() > 2 * 1024 * 1024 {
        return Err(());
    }
    String::from_utf8(result.stdout).map_err(|_| ())
}

fn antigravity_executable(path: &str) -> bool {
    // /proc/<pid>/exe keeps pointing at the running image after an updater
    // replaces it, but appends this suffix to its symlink target.
    #[cfg(target_os = "linux")]
    let path = path.strip_suffix(" (deleted)").unwrap_or(path);
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let file = path.rsplit('/').next().unwrap_or("");
    let language_server = file == "language_server"
        || file == "language_server.exe"
        || file.starts_with("language_server_")
        || file.starts_with("language-server");
    // Require an Antigravity directory in the actual executable path. A prompt
    // or arbitrary argument merely mentioning Antigravity is never sufficient.
    language_server
        && path.split('/').any(|part| {
            part == "antigravity"
                || part == "antigravity.app"
                || part == "antigravity ide.app"
                || part == "antigravity-ide"
                || part == "antigravity-cli"
                || part == "antigravity_cli"
        })
}

fn flag_value(command: &str, flag: &str) -> Option<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    for character in command.chars() {
        if let Some(expected) = quote {
            if character == expected {
                quote = None
            } else {
                word.push(character)
            }
        } else if character == '\'' || character == '"' {
            quote = Some(character);
        } else if character.is_whitespace() {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(character);
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    for (index, word) in words.iter().enumerate() {
        let value = word.strip_prefix(&format!("{flag}=")).or_else(|| {
            (word == flag)
                .then(|| words.get(index + 1).map(String::as_str))
                .flatten()
        });
        if let Some(value) =
            value.filter(|v| !v.is_empty() && v.len() <= 4096 && !v.starts_with("--"))
        {
            return Some(value.into());
        }
    }
    None
}

fn hub_filename(name: &str) -> bool {
    name.strip_prefix("hub_")
        .and_then(|v| v.strip_suffix(".json"))
        .is_some_and(|port| {
            !port.is_empty()
                && port.bytes().all(|b| b.is_ascii_digit())
                && port.parse::<u16>().is_ok_and(|port| port > 0)
        })
}

fn matching_hub(value: &serde_json::Value, pid: u32, owned_ports: &[u16]) -> Option<LocalServer> {
    if value.get("pid")?.as_u64()? != u64::from(pid) {
        return None;
    }
    let port = |key| {
        value
            .get(key)
            .and_then(|v| v.as_u64())
            .and_then(|v| u16::try_from(v).ok())
            .filter(|p| *p > 0 && owned_ports.contains(p))
    };
    let https_port = port("httpsPort");
    let http_port = port("httpPort");
    let mut ports: Vec<_> = https_port.into_iter().chain(http_port).collect();
    ports.sort_unstable();
    ports.dedup();
    if ports.is_empty() {
        return None;
    }
    let token = value.get("csrfToken")?.as_str()?;
    if token.is_empty() || token.len() > 4096 || !token.bytes().all(|b| (0x21..=0x7e).contains(&b))
    {
        return None;
    }
    Some(LocalServer {
        ports,
        csrf_token: Some(token.into()),
        https_port,
    })
}

/// Antigravity itself publishes these local daemon discovery records. They
/// contain only the local RPC session identity, not Google OAuth credentials.
/// Read a record only after executable/owner/listener validation; accept no URL
/// or host from disk and never retain or log the record or its transient token.
fn daemon_hub(pid: u32, owned_ports: &[u16]) -> Option<LocalServer> {
    const MAX_HUB_BYTES: usize = 64 * 1024;
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    let directory = std::path::PathBuf::from(home)
        .join(".gemini")
        .join("antigravity")
        .join("daemon");
    let mut paths: Vec<_> = std::fs::read_dir(directory)
        .ok()?
        .take(256)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| entry.file_name().to_str().is_some_and(hub_filename))
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    for path in paths {
        let Ok(file) = std::fs::File::open(path) else {
            continue;
        };
        let mut data = Vec::new();
        if file
            .take((MAX_HUB_BYTES + 1) as u64)
            .read_to_end(&mut data)
            .is_err()
            || data.len() > MAX_HUB_BYTES
        {
            clear_bytes(&mut data);
            continue;
        }
        let result = serde_json::from_slice::<serde_json::Value>(&data)
            .ok()
            .and_then(|value| matching_hub(&value, pid, owned_ports));
        clear_bytes(&mut data);
        if result.is_some() {
            return result;
        }
    }
    None
}

#[cfg(windows)]
async fn discover_inner() -> Result<Vec<LocalServer>, ()> {
    // The full command line is captured only inside this helper and never
    // emitted, logged, persisted, or included in an error. Check process owner
    // before collecting its command line or owned listening ports.
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$currentName = [Security.Principal.WindowsIdentity]::GetCurrent().Name
$candidates = @(Get-CimInstance Win32_Process -Filter "Name LIKE 'language_server%' OR Name LIKE 'language-server%'" | Where-Object {
  $_.ExecutablePath -and ($_.ExecutablePath -match '(?i)[\\/](Antigravity|Antigravity-IDE|Antigravity-CLI)[\\/]')
} | Sort-Object ProcessId)
$owned = @()
foreach ($candidate in $candidates) {
  try {
    $owner = Invoke-CimMethod -InputObject $candidate -MethodName GetOwner -ErrorAction Stop
    if ($owner.ReturnValue -eq 0 -and (($owner.Domain + '\' + $owner.User) -ieq $currentName)) { $owned += $candidate }
  } catch {}
  if ($owned.Count -ge 8) { break }
}
if ($owned.Count -eq 0) { Write-Output '[]'; exit 0 }
$listeners = @()
foreach ($line in (& netstat.exe -ano -p tcp)) {
    $parts = $line.Trim() -split '\s+'
    if ($parts.Count -ge 5 -and $parts[0] -eq 'TCP' -and $parts[3] -eq 'LISTENING' -and $parts[1] -match '^(127\.0\.0\.1|0\.0\.0\.0|\[::\]|\[::1\]):(\d+)$') {
      $listeners += [pscustomobject]@{ LocalPort = [int]$Matches[2]; OwningProcess = [int]$parts[4] }
    }
}
if ($listeners.Count -eq 0) {
  try { $listeners = @(Get-NetTCPConnection -State Listen -ErrorAction Stop | Where-Object { $_.LocalAddress -in @('127.0.0.1','0.0.0.0','::','::1') }) } catch {}
}
$rows = @()
foreach ($candidate in $owned) {
  $ports = @($listeners | Where-Object { $_.OwningProcess -eq $candidate.ProcessId } | Select-Object -ExpandProperty LocalPort -Unique | Select-Object -First 8)
  $rows += [pscustomobject]@{ pid = $candidate.ProcessId; path = $candidate.ExecutablePath; command = $candidate.CommandLine; ports = $ports }
}
ConvertTo-Json -InputObject @($rows) -Depth 4 -Compress
"#;
    let data = output(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", SCRIPT],
    )
    .await?;
    let records: serde_json::Value =
        serde_json::from_str(data.trim_start_matches('\u{feff}').trim()).map_err(|_| ())?;
    let records = records.as_array().ok_or(())?;
    let mut servers = Vec::new();
    for record in records.iter().take(8) {
        if !record
            .get("path")
            .and_then(|v| v.as_str())
            .is_some_and(antigravity_executable)
        {
            continue;
        }
        let mut ports: Vec<u16> = record
            .get("ports")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| u16::try_from(v.as_u64()?).ok())
            .filter(|p| *p > 0)
            .take(8)
            .collect();
        ports.sort_unstable();
        ports.dedup();
        let Some(pid) = record
            .get("pid")
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
        else {
            continue;
        };
        if let Some(hub) = daemon_hub(pid, &ports) {
            servers.push(hub);
            continue;
        }
        let command = record.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let https_port = flag_value(command, "--https_server_port")
            .and_then(|v| v.parse::<u16>().ok())
            .filter(|p| ports.contains(p));
        let csrf_token = flag_value(command, "--csrf_token");
        servers.push(LocalServer {
            ports,
            csrf_token,
            https_port,
        });
    }
    Ok(servers)
}

#[cfg(not(windows))]
async fn discover_inner() -> Result<Vec<LocalServer>, ()> {
    let user = output("id", &["-u"]).await?;
    let user = user.trim();
    if user.is_empty() || !user.bytes().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    let processes = output("ps", &["-ww", "-u", user, "-o", "pid=,comm="]).await?;
    let mut servers = Vec::new();
    let mut process_lines: Vec<_> = processes.lines().collect();
    process_lines.sort_by_key(|line| {
        line.trim()
            .split_whitespace()
            .next()
            .and_then(|pid| pid.parse::<u32>().ok())
            .unwrap_or(u32::MAX)
    });
    for line in process_lines {
        let Some((pid, path)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let path = path.trim();
        let Ok(pid_number) = pid.parse::<u32>() else {
            continue;
        };
        #[cfg(target_os = "linux")]
        let executable = std::fs::read_link(format!("/proc/{pid_number}/exe"))
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.into());
        #[cfg(not(target_os = "linux"))]
        let executable = path.to_owned();
        if !antigravity_executable(&executable) {
            continue;
        }
        let command = match output("ps", &["-ww", "-p", pid, "-o", "args="]).await {
            Ok(v) => v,
            Err(()) => continue,
        };
        let mut ports = match output(
            "lsof",
            &["-nP", "-a", "-p", pid, "-iTCP", "-sTCP:LISTEN", "-Fn"],
        )
        .await
        {
            Ok(listeners) => listeners
                .lines()
                .filter_map(parse_lsof_port)
                .collect::<Vec<_>>(),
            Err(()) => Vec::new(),
        };
        #[cfg(target_os = "linux")]
        if ports.is_empty() {
            ports = linux_ports(pid_number);
        }
        ports.sort_unstable();
        ports.dedup();
        ports.truncate(8);
        if let Some(hub) = daemon_hub(pid_number, &ports) {
            servers.push(hub);
            if servers.len() >= 8 {
                break;
            }
            continue;
        }
        let https_port = flag_value(&command, "--https_server_port")
            .and_then(|v| v.parse::<u16>().ok())
            .filter(|p| ports.contains(p));
        let csrf_token = flag_value(&command, "--csrf_token");
        servers.push(LocalServer {
            ports,
            csrf_token,
            https_port,
        });
        if servers.len() >= 8 {
            break;
        }
    }
    Ok(servers)
}

fn clear_bytes(data: &mut [u8]) {
    for byte in data {
        // SAFETY: byte is an initialized, exclusively borrowed byte. Volatile
        // clearing prevents local session contents lingering after drop.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
}

#[cfg(any(not(windows), test))]
fn parse_lsof_port(line: &str) -> Option<u16> {
    let endpoint = line.strip_prefix('n')?;
    let (host, port) = endpoint.rsplit_once(':')?;
    if !matches!(host, "127.0.0.1" | "*" | "[::]" | "[::1]" | "::" | "::1") {
        return None;
    }
    port.parse::<u16>().ok().filter(|p| *p > 0)
}

#[cfg(target_os = "linux")]
fn linux_ports(pid: u32) -> Vec<u16> {
    use std::collections::HashSet;
    let descriptors = match std::fs::read_dir(format!("/proc/{pid}/fd")) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let inodes: HashSet<String> = descriptors
        .take(2048)
        .filter_map(Result::ok)
        .filter_map(|entry| std::fs::read_link(entry.path()).ok())
        .filter_map(|path| {
            path.to_str()?
                .strip_prefix("socket:[")?
                .strip_suffix(']')
                .map(str::to_owned)
        })
        .collect();
    let mut ports = Vec::new();
    for table in ["tcp", "tcp6"] {
        let Ok(contents) = std::fs::read_to_string(format!("/proc/{pid}/net/{table}")) else {
            continue;
        };
        for row in contents.lines().skip(1) {
            if let Some(port) = linux_listener_port(row, &inodes) {
                ports.push(port);
            }
        }
    }
    ports
}

#[cfg(target_os = "linux")]
fn linux_listener_port(row: &str, owned_inodes: &std::collections::HashSet<String>) -> Option<u16> {
    let parts: Vec<_> = row.split_whitespace().collect();
    // The network table belongs to the whole namespace. Only socket inodes
    // present in this process's fd directory establish listener ownership.
    if parts.len() < 10 || parts[3] != "0A" || !owned_inodes.contains(parts[9]) {
        return None;
    }
    let (host, port) = parts[1].split_once(':')?;
    if !matches!(
        host,
        "0100007F"
            | "00000000"
            | "00000000000000000000000000000000"
            | "00000000000000000000000001000000"
    ) {
        return None;
    }
    u16::from_str_radix(port, 16).ok().filter(|port| *port > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_identity_comes_from_its_path() {
        assert!(antigravity_executable(
            r"C:\Users\user\AppData\Local\Programs\Antigravity\resources\app.asar.unpacked\language_server.exe"
        ));
        assert!(antigravity_executable(
            "/Applications/Antigravity IDE.app/Contents/Resources/app/extensions/antigravity/bin/language_server_macos_arm"
        ));
        assert!(!antigravity_executable("/tmp/language_server"));
        assert!(!antigravity_executable(
            "/tmp/antigravity-helper/language_server"
        ));
        assert!(!antigravity_executable("/tmp/antigravity/node"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn running_linux_image_remains_discoverable_after_an_update() {
        for executable in [
            "/usr/share/antigravity/resources/app/extensions/antigravity/bin/language_server",
            "/usr/share/antigravity/resources/app/extensions/antigravity/bin/language_server_linux_x64",
        ] {
            assert!(antigravity_executable(executable));
            assert!(antigravity_executable(&format!("{executable} (deleted)")));
        }
        assert!(!antigravity_executable(
            "/tmp/language_server_linux_x64 (deleted)"
        ));
        assert!(!antigravity_executable(
            "/usr/share/antigravity/bin/language_server (deleted).bak"
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn proc_listener_rows_require_an_owned_local_listening_socket() {
        let inodes = std::collections::HashSet::from(["12345".to_owned()]);
        let row = |host: &str, port: &str, state: &str, inode: &str| {
            format!(
                "0: {host}:{port} 00000000:0000 {state} 00000000:00000000 00:00000000 00000000 1000 0 {inode} 1"
            )
        };
        for host in [
            "0100007F",
            "00000000",
            "00000000000000000000000001000000",
            "00000000000000000000000000000000",
        ] {
            assert_eq!(
                linux_listener_port(&row(host, "3039", "0A", "12345"), &inodes),
                Some(12345)
            );
        }
        for invalid in [
            row("0100007F", "3039", "0A", "54321"),
            row("0100007F", "3039", "01", "12345"),
            row("0101A8C0", "3039", "0A", "12345"),
            row("0100007F", "0000", "0A", "12345"),
            row("0100007F", "invalid", "0A", "12345"),
            "not a network table row".into(),
        ] {
            assert_eq!(linux_listener_port(&invalid, &inodes), None);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn proc_discovery_finds_the_current_process_loopback_listener() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(linux_ports(std::process::id()).contains(&port));
        assert!(linux_ports(u32::MAX).is_empty());
        drop(listener);
        assert!(!linux_ports(std::process::id()).contains(&port));
    }

    #[test]
    fn parses_transient_flags_without_confusing_other_arguments() {
        assert_eq!(
            flag_value("server --csrf_token 'abc-123' --port 10", "--csrf_token").as_deref(),
            Some("abc-123")
        );
        assert_eq!(
            flag_value("server --csrf_token=abc-123", "--csrf_token").as_deref(),
            Some("abc-123")
        );
        assert_eq!(
            flag_value("server --not_csrf_token abc", "--csrf_token"),
            None
        );
        assert_eq!(
            flag_value("server --csrf_token --other value", "--csrf_token"),
            None
        );
    }

    #[test]
    fn listening_ports_accept_loopback_and_wildcard_only() {
        assert_eq!(parse_lsof_port("n127.0.0.1:12345"), Some(12345));
        assert_eq!(parse_lsof_port("n*:12345"), Some(12345));
        assert_eq!(parse_lsof_port("n192.168.1.2:12345"), None);
        assert_eq!(parse_lsof_port("n127.0.0.1:0"), None);
        assert_eq!(parse_lsof_port("p12345"), None);
    }

    #[test]
    fn daemon_record_requires_exact_live_pid_and_owned_ports() {
        let value = serde_json::json!({"pid":42,"httpsPort":1234,"httpPort":1235,"csrfToken":"local-fixture"});
        assert!(matching_hub(&value, 43, &[1234, 1235]).is_none());
        assert!(matching_hub(&value, 42, &[9999]).is_none());
        let server = matching_hub(&value, 42, &[1234]).unwrap();
        assert_eq!(server.ports, vec![1234]);
        assert_eq!(server.https_port, Some(1234));
        assert!(server.csrf_token.is_some());
        assert!(
            matching_hub(
                &serde_json::json!({"pid":42,"httpsPort":1234,"csrfToken":"bad\r\nvalue"}),
                42,
                &[1234]
            )
            .is_none()
        );
    }

    #[test]
    fn daemon_discovery_uses_only_port_named_records() {
        assert!(hub_filename("hub_1234.json"));
        for name in [
            "auth.json",
            "hub_../auth.json",
            "hub_.json",
            "hub_999999.json",
            "hub_1234.json.bak",
            "hub_0.json",
        ] {
            assert!(!hub_filename(name));
        }
    }
}
