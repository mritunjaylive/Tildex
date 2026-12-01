use tauri::command;

#[cfg(target_os = "windows")]
const SUPPORTED_EXTENSIONS: &[&str] = &[".md", ".markdown", ".mdown"];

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
