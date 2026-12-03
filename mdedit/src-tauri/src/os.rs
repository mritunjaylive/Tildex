use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::process::Stdio;
use std::sync::Mutex;
use tauri::command;

#[cfg(target_os = "windows")]
const SUPPORTED_EXTENSIONS: &[&str] = &[".md", ".markdown", ".mdown", ".txt"];

const GITHUB_RELEASES_API: &str = "https://api.github.com/repos/mritunjaylive/Tildex/releases/latest";
const GITHUB_RELEASES_LIST_API: &str = "https://api.github.com/repos/mritunjaylive/Tildex/releases?per_page=1";

const TRUSTED_RELEASE_PREFIX: &str = "https://github.com/mritunjaylive/Tildex/releases/download/";

#[derive(Debug, Clone)]
pub struct ApprovedUpdateOffer {
    pub download_url: String,
    pub asset_name: String,
    pub expected_sha256: Option<String>,
}

#[derive(Default)]
pub struct ApprovedUpdateState(pub Mutex<Option<ApprovedUpdateOffer>>);

#[derive(Debug, Deserialize)]
pub struct AiChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct UpdateCheckResult {
    pub has_update: bool,
    pub latest_version: String,
    pub tag_name: String,
    pub release_name: String,
    pub release_url: String,
    pub published_at: String,
    pub asset_name: Option<String>,
    pub download_url: Option<String>,
    pub asset_size: Option<u64>,
    pub message: String,
}

#[cfg(target_os = "windows")]
fn run_reg(args: &[&str]) -> Result<std::process::Output, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    std::process::Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run reg.exe: {e}"))
}

/// Check whether "Open with Tildex" is registered in the Windows Explorer context menu.
#[command]
pub fn is_context_menu_registered() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = run_reg(&[
            "query",
            r"HKCU\Software\Classes\SystemFileAssociations\.md\shell\OpenWithTildex",
        ]) {
            return out.status.success();
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Register "Open with Tildex" in the Windows Explorer context menu for supported Markdown extensions.
#[command]
pub fn register_context_menu() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|e| format!("Cannot resolve executable path: {e}"))?;
        let exe_str = exe.to_string_lossy();
        let icon_val = format!("\"{}\",0", exe_str);
        let cmd_val = format!("\"{}\" \"%1\"", exe_str);

        for ext in SUPPORTED_EXTENSIONS {
            let shell_key = format!(
                r"HKCU\Software\Classes\SystemFileAssociations\{}\shell\OpenWithTildex",
                ext
            );
            let cmd_key = format!(r"{}\command", shell_key);

            let out1 = run_reg(&["add", &shell_key, "/ve", "/t", "REG_SZ", "/d", "Open with Tildex", "/f"])?;
            if !out1.status.success() {
                return Err(String::from_utf8_lossy(&out1.stderr).into_owned());
            }

            let out2 = run_reg(&["add", &shell_key, "/v", "Icon", "/t", "REG_SZ", "/d", &icon_val, "/f"])?;
            if !out2.status.success() {
                return Err(String::from_utf8_lossy(&out2.stderr).into_owned());
            }

            let out3 = run_reg(&["add", &cmd_key, "/ve", "/t", "REG_SZ", "/d", &cmd_val, "/f"])?;
            if !out3.status.success() {
                return Err(String::from_utf8_lossy(&out3.stderr).into_owned());
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Explorer context menu integration is only supported on Windows.".to_string())
    }
}

/// Remove "Open with Tildex" from the Windows Explorer context menu.
#[command]
pub fn unregister_context_menu() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        for ext in SUPPORTED_EXTENSIONS {
            let shell_key = format!(
                r"HKCU\Software\Classes\SystemFileAssociations\{}\shell\OpenWithTildex",
                ext
            );
            let _ = run_reg(&["delete", &shell_key, "/f"]);
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Explorer context menu integration is only supported on Windows.".to_string())
    }
}

fn run_curl_json(url: &str) -> Result<(u16, String), String> {
    let mut cmd = std::process::Command::new("curl");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd
        .args([
            "-sL",
            "-w",
            "\n%{http_code}",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Tildex-Updater/1.0",
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke curl: {e}"))?;

    let raw = String::from_utf8_lossy(&out.stdout);
    let (body, code_str) = match raw.rfind('\n') {
        Some(idx) => (&raw[..idx], raw[idx + 1..].trim()),
        None => ("", raw.trim()),
    };
    let code = code_str.parse::<u16>().unwrap_or(0);
    if code == 0 && !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok((code, body.to_string()))
}

fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    Some((major, minor, patch))
}

fn extract_version_from_asset_name(name: &str) -> Option<String> {
    for seg in name.split(['_', '-']) {
        if let Some((a, b, c)) = parse_semver_tuple(seg) {
            return Some(format!("{a}.{b}.{c}"));
        }
    }
    None
}

fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

fn extract_commit_from_release(release_name: &str, release_body: &str) -> Option<String> {
    for hay in [release_name, release_body] {
        if let Some(idx) = hay.find("[sha:") {
            let after = &hay[idx + 5..];
            if let Some(end) = after.find(']') {
                let sha = after[..end].trim();
                if sha.len() >= 7 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Some(sha[..7].to_ascii_lowercase());
                }
            }
        }
    }
    None
}

fn evaluate_update_status(
    current_version: &str,
    latest_version: &str,
    tag_name: &str,
    has_installer: bool,
    current_commit: &str,
    release_commit: Option<&str>,
) -> (bool, String) {
    let semver_newer = is_newer_version(current_version, latest_version);
    if semver_newer && has_installer {
        return (true, format!("Update available: v{latest_version}"));
    }
    if semver_newer {
        return (true, format!("Update available: v{latest_version} (view on GitHub)"));
    }

    let is_rolling_latest = tag_name.eq_ignore_ascii_case("latest");
    if is_rolling_latest && has_installer && !current_commit.is_empty() {
        if let Some(rc) = release_commit {
            if !rc.eq_ignore_ascii_case(current_commit) {
                return (
                    true,
                    format!("Newer build available on GitHub (v{latest_version} · {rc})."),
                );
            }
        }
    }

    (false, format!("You are on the latest version (v{current_version})."))
}

/// Strictly allow release installer & checksum URLs under the official Tildex repository.
pub fn is_trusted_release_download_url(url: &str) -> bool {
    url.starts_with(TRUSTED_RELEASE_PREFIX)
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Parse a SHA-256 hex digest for `asset_name` from a `SHA256SUMS.txt` or `.sha256` payload.
pub fn parse_sha256_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    let mut single_hash_fallback: Option<String> = None;
    let lines: Vec<&str> = sums_text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();

    for line in &lines {
        let mut parts = line.split_whitespace();
        let first = match parts.next() {
            Some(tok) => tok,
            None => continue,
        };
        if first.len() != 64 || !first.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let hex = first.to_ascii_lowercase();
        if let Some(name_part) = parts.next() {
            let clean_name = name_part.trim_start_matches('*');
            let base_name = clean_name.rsplit(['/', '\\']).next().unwrap_or(clean_name);
            if base_name == asset_name {
                return Some(hex);
            }
        } else if lines.len() == 1 {
            single_hash_fallback = Some(hex);
        }
    }
    single_hash_fallback
}

fn fetch_text_from_trusted_url(url: &str) -> Result<String, String> {
    if !is_trusted_release_download_url(url) {
        return Err("Untrusted checksum URL.".to_string());
    }
    let mut cmd = std::process::Command::new("curl");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd
        .args([
            "-fsSL",
            "--max-time",
            "20",
            "-H",
            "User-Agent: Tildex-Updater/1.0",
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to fetch checksums: {e}"))?;

    if !out.status.success() {
        return Err(format!(
            "Checksum fetch failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn verify_file_sha256(path: &std::path::Path, expected_hex: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Failed to open downloaded installer: {e}"))?;
    let mut reader = std::io::BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Failed reading installer: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let actual_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    if actual_hex != expected_hex.to_ascii_lowercase() {
        return Err(format!(
            "SHA-256 verification failed (expected {expected_hex}, got {actual_hex})."
        ));
    }
    Ok(())
}

/// Check GitHub Releases (`mritunjaylive/Tildex`) for the latest Windows distribution.
#[command]
pub async fn check_github_update(
    current_version: String,
    approved_state: tauri::State<'_, ApprovedUpdateState>,
) -> Result<UpdateCheckResult, String> {
    let result_and_offer = tokio::task::spawn_blocking(move || -> Result<(UpdateCheckResult, Option<ApprovedUpdateOffer>), String> {
        let (code, body) = run_curl_json(GITHUB_RELEASES_API)?;
        let release: serde_json::Value = if code == 200 {
            serde_json::from_str(&body).map_err(|e| format!("Invalid GitHub JSON: {e}"))?
        } else if code == 404 {
            let (list_code, list_body) = run_curl_json(GITHUB_RELEASES_LIST_API)?;
            if list_code != 200 {
                return Ok((UpdateCheckResult {
                    has_update: false,
                    latest_version: current_version.clone(),
                    tag_name: String::new(),
                    release_name: String::new(),
                    release_url: "https://github.com/mritunjaylive/Tildex/releases".to_string(),
                    published_at: String::new(),
                    asset_name: None,
                    download_url: None,
                    asset_size: None,
                    message: format!("Version {current_version} (no GitHub releases published yet)"),
                }, None));
            }
            let arr: Vec<serde_json::Value> =
                serde_json::from_str(&list_body).map_err(|e| format!("Invalid release list: {e}"))?;
            match arr.into_iter().next() {
                Some(first) => first,
                None => {
                    return Ok((UpdateCheckResult {
                        has_update: false,
                        latest_version: current_version.clone(),
                        tag_name: String::new(),
                        release_name: String::new(),
                        release_url: "https://github.com/mritunjaylive/Tildex/releases".to_string(),
                        published_at: String::new(),
                        asset_name: None,
                        download_url: None,
                        asset_size: None,
                        message: format!("Version {current_version} (no GitHub releases published yet)"),
                    }, None));
                }
            }
        } else {
            return Err(format!("GitHub API returned HTTP {code}"));
        };

        let tag_name = release["tag_name"].as_str().unwrap_or("").to_string();
        let release_name = release["name"].as_str().unwrap_or(&tag_name).to_string();
        let release_body = release["body"].as_str().unwrap_or("");
        let release_url = release["html_url"]
            .as_str()
            .unwrap_or("https://github.com/mritunjaylive/Tildex/releases")
            .to_string();
        let published_at = release["published_at"].as_str().unwrap_or("").to_string();

        let assets = release["assets"].as_array().cloned().unwrap_or_default();
        let mut chosen: Option<(String, String, Option<u64>)> = None;
        for priority in [0u8, 1u8, 2u8] {
            for asset in &assets {
                let name = asset["name"].as_str().unwrap_or("");
                let lower = name.to_lowercase();
                let matches = match priority {
                    0 => lower.ends_with("-setup.exe") || (lower.ends_with(".exe") && lower.contains("setup")),
                    1 => lower.ends_with(".msi"),
                    _ => lower.ends_with(".exe"),
                };
                if matches {
                    if let Some(url) = asset["browser_download_url"].as_str() {
                        if is_trusted_release_download_url(url) {
                            chosen = Some((name.to_string(), url.to_string(), asset["size"].as_u64()));
                            break;
                        }
                    }
                }
            }
            if chosen.is_some() {
                break;
            }
        }

        let mut expected_sha256: Option<String> = None;
        if let Some((ref chosen_name, _, _)) = chosen {
            let sums_asset_url = assets.iter().find_map(|a| {
                let n = a["name"].as_str().unwrap_or("");
                if n.eq_ignore_ascii_case("SHA256SUMS.txt")
                    || n.eq_ignore_ascii_case(&format!("{chosen_name}.sha256"))
                {
                    a["browser_download_url"]
                        .as_str()
                        .filter(|u| is_trusted_release_download_url(u))
                        .map(|s| s.to_string())
                } else {
                    None
                }
            });
            if let Some(url) = sums_asset_url {
                if let Ok(text) = fetch_text_from_trusted_url(&url) {
                    expected_sha256 = parse_sha256_for_asset(&text, chosen_name);
                }
            }
        }

        let tag_ver = parse_semver_tuple(&tag_name).map(|(a, b, c)| format!("{a}.{b}.{c}"));
        let asset_ver = chosen
            .as_ref()
            .and_then(|(n, _, _)| extract_version_from_asset_name(n));
        let latest_version = tag_ver
            .or(asset_ver)
            .unwrap_or_else(|| current_version.clone());

        let current_commit = option_env!("TILDEX_GIT_COMMIT").unwrap_or("");
        let release_commit = extract_commit_from_release(&release_name, release_body);
        let (has_update, message) = evaluate_update_status(
            &current_version,
            &latest_version,
            &tag_name,
            chosen.is_some(),
            current_commit,
            release_commit.as_deref(),
        );

        let offer = chosen.as_ref().map(|(n, u, _)| ApprovedUpdateOffer {
            download_url: u.clone(),
            asset_name: n.clone(),
            expected_sha256,
        });

        Ok((
            UpdateCheckResult {
                has_update,
                latest_version,
                tag_name,
                release_name,
                release_url,
                published_at,
                asset_name: chosen.as_ref().map(|(n, _, _)| n.clone()),
                download_url: chosen.as_ref().map(|(_, u, _)| u.clone()),
                asset_size: chosen.as_ref().and_then(|(_, _, s)| *s),
                message,
            },
            offer,
        ))
    })
    .await
    .map_err(|e| format!("Update check task failed: {e}"))??;

    if let Ok(mut guard) = approved_state.0.lock() {
        *guard = result_and_offer.1;
    }

    Ok(result_and_offer.0)
}

/// Download a verified Windows installer (.exe / .msi) from GitHub Releases and launch it.
#[command]
pub async fn download_and_install_update(
    download_url: String,
    asset_name: String,
    approved_state: tauri::State<'_, ApprovedUpdateState>,
) -> Result<String, String> {
    if !is_trusted_release_download_url(&download_url) {
        return Err("Refusing update download from untrusted URL.".to_string());
    }

    let approved = {
        let guard = approved_state
            .0
            .lock()
            .map_err(|_| "Failed to read approved update state.".to_string())?;
        guard.clone()
    };

    let offer = approved.ok_or_else(|| {
        "No verified update offer is cached. Please check for updates first.".to_string()
    })?;
    if offer.download_url != download_url || offer.asset_name != asset_name {
        return Err("Refusing unapproved update download mismatch.".to_string());
    }
    let expected_sha256 = offer.expected_sha256.ok_or_else(|| {
        "Release SHA256SUMS.txt checksum is missing; refusing unverified installer execution.".to_string()
    })?;

    let safe_name: String = asset_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let lower = safe_name.to_lowercase();
    if !(lower.ends_with(".exe") || lower.ends_with(".msi")) {
        return Err("Unsupported update asset type (expected .exe or .msi).".to_string());
    }

    let dest = std::env::temp_dir().join(&safe_name);
    let dest_str = dest.to_string_lossy().into_owned();

    tokio::task::spawn_blocking(move || {
        let mut cmd = std::process::Command::new("curl");
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let out = cmd
            .args([
                "-fSL",
                "--retry",
                "2",
                "-H",
                "User-Agent: Tildex-Updater/1.0",
                "-o",
                &dest_str,
                &download_url,
            ])
            .output()
            .map_err(|e| format!("Failed to download installer: {e}"))?;

        if !out.status.success() {
            let _ = std::fs::remove_file(&dest);
            return Err(format!(
                "Download failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }

        let meta = std::fs::metadata(&dest).map_err(|e| format!("Downloaded file missing: {e}"))?;
        if meta.len() < 50_000 {
            let _ = std::fs::remove_file(&dest);
            return Err("Downloaded file appears incomplete or invalid.".to_string());
        }

        if let Err(err) = verify_file_sha256(&dest, &expected_sha256) {
            let _ = std::fs::remove_file(&dest);
            return Err(err);
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            std::process::Command::new("cmd")
                .args(["/C", "start", "", &dest_str])
                .creation_flags(0x0800_0000)
                .spawn()
                .map_err(|e| format!("Failed to launch installer: {e}"))?;
        }

        Ok(dest_str)
    })
    .await
    .map_err(|e| format!("Update installer task failed: {e}"))?
}

fn validate_ai_base_url(base_url: &str) -> Result<String, String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err("Invalid AI endpoint URL.".to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    let is_local_http = lower.starts_with("http://localhost")
        || lower.starts_with("http://127.0.0.1")
        || lower.starts_with("http://[::1]");
    if !lower.starts_with("https://") && !is_local_http {
        return Err("AI endpoint must use https:// or local http://localhost.".to_string());
    }
    Ok(trimmed.to_string())
}

fn escape_curl_config_value(val: &str) -> String {
    let clean: String = val.chars().filter(|&c| c != '\r' && c != '\n').collect();
    clean.replace('\\', "\\\\").replace('"', "\\\"")
}

struct TempFileGuard(std::path::PathBuf);
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Proxy OpenAI-compatible chat completions from Rust so API keys never stay in browser fetch state
/// and requests succeed cleanly under strict WebView CSP.
#[command]
pub async fn ai_chat_completion(
    base_url: String,
    model: String,
    api_key: String,
    messages: Vec<AiChatMessage>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
) -> Result<String, String> {
    let clean_base = validate_ai_base_url(&base_url)?;
    let endpoint = format!("{clean_base}/chat/completions");

    let payload = serde_json::json!({
        "model": model,
        "messages": messages.into_iter().map(|m| serde_json::json!({
            "role": m.role,
            "content": m.content,
        })).collect::<Vec<_>>(),
        "temperature": temperature.unwrap_or(0.3),
        "max_tokens": max_tokens.unwrap_or(1024),
    });
    let payload_bytes =
        serde_json::to_vec(&payload).map_err(|e| format!("Failed to serialize AI payload: {e}"))?;

    tokio::task::spawn_blocking(move || {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let body_path = std::env::temp_dir().join(format!(
            "tildex_ai_req_{}_{unique}.json",
            std::process::id()
        ));
        std::fs::write(&body_path, &payload_bytes)
            .map_err(|e| format!("Failed to stage AI request body: {e}"))?;
        let _guard = TempFileGuard(body_path.clone());

        let mut cfg = format!("url = \"{}\"\n", escape_curl_config_value(&endpoint));
        cfg.push_str("header = \"Content-Type: application/json\"\n");
        let trimmed_key = api_key.trim();
        if !trimmed_key.is_empty() {
            cfg.push_str(&format!(
                "header = \"Authorization: Bearer {}\"\n",
                escape_curl_config_value(trimmed_key)
            ));
        }

        let data_arg = format!("@{}", body_path.to_string_lossy());
        let mut cmd = std::process::Command::new("curl");
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .args([
                "-sS",
                "-L",
                "--max-time",
                "60",
                "-X",
                "POST",
                "-w",
                "\n%{http_code}",
                "--data-binary",
                &data_arg,
                "-K",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn curl: {e}"))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(cfg.as_bytes())
                .map_err(|e| format!("Failed to pass request config to curl: {e}"))?;
        }

        let out = child
            .wait_with_output()
            .map_err(|e| format!("AI curl execution failed: {e}"))?;
        let raw = String::from_utf8_lossy(&out.stdout);
        let (body, code_str) = match raw.rfind('\n') {
            Some(idx) => (&raw[..idx], raw[idx + 1..].trim()),
            None => ("", raw.trim()),
        };
        let code = code_str.parse::<u16>().unwrap_or(0);

        if code == 0 && !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        if !(200..300).contains(&code) {
            let preview: String = body.chars().take(240).collect();
            return Err(format!("HTTP {code}: {preview}"));
        }

        let json: serde_json::Value =
            serde_json::from_str(body).map_err(|e| format!("Invalid AI response JSON: {e}"))?;
        let content = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if content.is_empty() {
            return Err("Empty completion returned by endpoint.".to_string());
        }
        Ok(content)
    })
    .await
    .map_err(|e| format!("AI request task failed: {e}"))?
}

/// Open the OS file explorer highlighting the given file or folder.
#[command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    let pb = std::path::PathBuf::from(path.trim());
    if !pb.exists() {
        return Err(format!("Path does not exist: {}", pb.display()));
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", pb.to_string_lossy()))
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &pb.to_string_lossy()])
            .spawn()
            .map_err(|e| format!("Failed to open Finder: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = if pb.is_dir() {
            pb
        } else {
            pb.parent().map(|p| p.to_path_buf()).unwrap_or(pb)
        };
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to open file manager: {e}"))?;
        Ok(())
    }
}

/// Return the path to the currently running Tildex executable (for MCP client config).
#[command]
pub fn get_executable_path() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Failed to resolve executable path: {e}"))?;
    let s = exe.to_string_lossy().into_owned();
    #[cfg(target_os = "windows")]
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        return Ok(stripped.to_string());
    }
    Ok(s)
}

/// Export the current main webview contents directly to a `.pdf` file via Windows WebView2 `PrintToPdf`
/// with native page size, margins, background colors, and header/footer suppression.
#[command]
pub async fn export_webview_pdf(
    app: tauri::AppHandle,
    output_path: String,
    page_size: String,
    margin_mm: f64,
    include_browser_headers: bool,
    title: String,
) -> Result<(), String> {
    let trimmed = output_path.trim().to_string();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Invalid PDF output path.".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        use tauri::Manager;
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Environment6, ICoreWebView2_7,
        };
        use webview2_com::PrintToPdfCompletedHandler;
        use windows_core::{Interface, PCWSTR};

        let window = app
            .get_webview_window("main")
            .ok_or_else(|| "Main window not found.".to_string())?;

        let (tx, rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
        let (page_w, page_h) = match page_size.to_ascii_lowercase().as_str() {
            "letter" => (8.5_f64, 11.0_f64),
            "legal" => (8.5_f64, 14.0_f64),
            _ => (8.27_f64, 11.69_f64),
        };
        let margin_in = (margin_mm / 25.4).clamp(0.0, 2.5);

        window
            .with_webview(move |webview| {
                let mut tx_opt = Some(tx);
                let init_res: Result<(), String> = (|| unsafe {
                    let controller = webview.controller();
                    let core = controller.CoreWebView2().map_err(|e| e.to_string())?;
                    let core7: ICoreWebView2_7 = core.cast().map_err(|e| e.to_string())?;
                    let env = webview.environment();
                    let env6: ICoreWebView2Environment6 = env.cast().map_err(|e| e.to_string())?;

                    let settings = env6.CreatePrintSettings().map_err(|e| e.to_string())?;
                    settings.SetPageWidth(page_w).map_err(|e| e.to_string())?;
                    settings.SetPageHeight(page_h).map_err(|e| e.to_string())?;
                    settings.SetMarginTop(margin_in).map_err(|e| e.to_string())?;
                    settings.SetMarginBottom(margin_in).map_err(|e| e.to_string())?;
                    settings.SetMarginLeft(margin_in).map_err(|e| e.to_string())?;
                    settings.SetMarginRight(margin_in).map_err(|e| e.to_string())?;
                    settings.SetShouldPrintBackgrounds(true).map_err(|e| e.to_string())?;
                    settings
                        .SetShouldPrintHeaderAndFooter(include_browser_headers)
                        .map_err(|e| e.to_string())?;

                    if include_browser_headers && !title.trim().is_empty() {
                        let wide_title: Vec<u16> =
                            title.trim().encode_utf16().chain(std::iter::once(0)).collect();
                        let _ = settings.SetHeaderTitle(PCWSTR(wide_title.as_ptr()));
                    }

                    let wide_path: Vec<u16> =
                        trimmed.encode_utf16().chain(std::iter::once(0)).collect();
                    let cb_tx = tx_opt.take();
                    let handler = PrintToPdfCompletedHandler::create(Box::new(move |err, ok| {
                        if let Some(sender) = cb_tx {
                            let res = match err {
                                Err(e) => Err(format!("PDF export failed: {e}")),
                                Ok(()) if ok => Ok(()),
                                Ok(()) => Err("WebView2 reported PDF export did not succeed.".to_string()),
                            };
                            let _ = sender.send(res);
                        }
                        Ok(())
                    }));

                    core7
                        .PrintToPdf(PCWSTR(wide_path.as_ptr()), &settings, &handler)
                        .map_err(|e| format!("Failed to start PDF export: {e}"))?;
                    Ok(())
                })();

                if let Err(err) = init_res {
                    if let Some(sender) = tx_opt.take() {
                        let _ = sender.send(Err(err));
                    }
                }
            })
            .map_err(|e| e.to_string())?;

        rx.await
            .map_err(|_| "PDF export was cancelled before completion.".to_string())?
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, page_size, margin_mm, include_browser_headers, title);
        Err("Direct WebView PDF export is only supported on Windows.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison_and_asset_version() {
        assert!(is_newer_version("1.0.0", "1.0.1"));
        assert!(is_newer_version("1.0.0", "v1.1.0"));
        assert!(!is_newer_version("1.0.0", "1.0.0"));
        assert!(!is_newer_version("1.2.0", "1.1.9"));
        assert_eq!(
            extract_version_from_asset_name("Tildex_1.2.3_x64-setup.exe"),
            Some("1.2.3".to_string())
        );
        assert_eq!(
            extract_commit_from_release("Tildex v1.0.0 [sha:e8eec21]", ""),
            Some("e8eec21".to_string())
        );

        let (up_same, _) = evaluate_update_status(
            "1.0.0",
            "1.0.0",
            "latest",
            true,
            "e8eec21",
            Some("e8eec21"),
        );
        assert!(!up_same, "same version & same commit must not report update");

        let (up_no_sha, _) =
            evaluate_update_status("1.0.0", "1.0.0", "latest", true, "e8eec21", None);
        assert!(!up_no_sha, "same version with no commit marker must not report update");

        let (up_new_sha, _) = evaluate_update_status(
            "1.0.0",
            "1.0.0",
            "latest",
            true,
            "e8eec21",
            Some("abc1234"),
        );
        assert!(up_new_sha, "rolling latest with newer commit sha should offer update");
    }

    #[test]
    fn test_updater_url_and_sha256_parsing() {
        assert!(is_trusted_release_download_url(
            "https://github.com/mritunjaylive/Tildex/releases/download/latest/Tildex_1.0.0_x64-setup.exe"
        ));
        assert!(!is_trusted_release_download_url("https://github.com/other/repo/releases/download/v1/a.exe"));
        assert!(!is_trusted_release_download_url("https://objects.githubusercontent.com/some/path/a.exe"));

        let sums = "\
abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789  Tildex_1.0.0_x64_en-US.msi\n\
0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF *Tildex_1.0.0_x64-setup.exe\n";
        assert_eq!(
            parse_sha256_for_asset(sums, "Tildex_1.0.0_x64-setup.exe"),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(parse_sha256_for_asset(sums, "missing.exe"), None);
    }

    #[test]
    fn test_validate_ai_base_url() {
        assert_eq!(validate_ai_base_url("https://api.openai.com/v1/"), Ok("https://api.openai.com/v1".to_string()));
        assert_eq!(validate_ai_base_url("http://localhost:11434/v1"), Ok("http://localhost:11434/v1".to_string()));
        assert!(validate_ai_base_url("--config").is_err());
        assert!(validate_ai_base_url("file:///etc/passwd").is_err());
        assert!(validate_ai_base_url("http://example.com/v1").is_err());
    }
}
