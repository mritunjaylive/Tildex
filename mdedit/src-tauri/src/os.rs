use serde::Serialize;
use tauri::command;

#[cfg(target_os = "windows")]
const SUPPORTED_EXTENSIONS: &[&str] = &[".md", ".markdown", ".mdown", ".txt"];

const GITHUB_RELEASES_API: &str = "https://api.github.com/repos/mritunjaylive/Tildex/releases/latest";
const GITHUB_RELEASES_LIST_API: &str = "https://api.github.com/repos/mritunjaylive/Tildex/releases?per_page=1";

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

/// Check GitHub Releases (`mritunjaylive/Tildex`) for the latest Windows distribution.
#[command]
pub async fn check_github_update(current_version: String) -> Result<UpdateCheckResult, String> {
    tokio::task::spawn_blocking(move || {
        let (code, body) = run_curl_json(GITHUB_RELEASES_API)?;
        let release: serde_json::Value = if code == 200 {
            serde_json::from_str(&body).map_err(|e| format!("Invalid GitHub JSON: {e}"))?
        } else if code == 404 {
            let (list_code, list_body) = run_curl_json(GITHUB_RELEASES_LIST_API)?;
            if list_code != 200 {
                return Ok(UpdateCheckResult {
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
                });
            }
            let arr: Vec<serde_json::Value> =
                serde_json::from_str(&list_body).map_err(|e| format!("Invalid release list: {e}"))?;
            match arr.into_iter().next() {
                Some(first) => first,
                None => {
                    return Ok(UpdateCheckResult {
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
                    });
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
                        chosen = Some((name.to_string(), url.to_string(), asset["size"].as_u64()));
                        break;
                    }
                }
            }
            if chosen.is_some() {
                break;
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

        Ok(UpdateCheckResult {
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
        })
    })
    .await
    .map_err(|e| format!("Update check task failed: {e}"))?
}

/// Download a Windows installer (.exe / .msi) from GitHub Releases and launch it.
#[command]
pub async fn download_and_install_update(
    download_url: String,
    asset_name: String,
) -> Result<String, String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
        && !download_url.starts_with("https://release-assets.githubusercontent.com/")
    {
        return Err("Refusing update download from untrusted host.".to_string());
    }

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
            return Err(format!(
                "Download failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }

        let meta = std::fs::metadata(&dest).map_err(|e| format!("Downloaded file missing: {e}"))?;
        if meta.len() < 50_000 {
            return Err("Downloaded file appears incomplete or invalid.".to_string());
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
}
