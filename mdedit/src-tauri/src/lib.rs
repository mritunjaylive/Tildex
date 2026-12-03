mod export;
mod fs;
mod git;
pub mod mcp;
mod os;
mod render;
mod search;

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

/// Payload sent to the frontend when a file or folder should be opened
#[derive(Clone, serde::Serialize)]
struct OpenPathPayload {
    path: String,
}

/// Holds CLI / context-menu / stdin paths passed at startup until the frontend consumes them.
struct PendingOpenFile(Mutex<Option<String>>);
struct PendingOpenFolder(Mutex<Option<String>>);
struct PendingStdin(Mutex<Option<String>>);

#[tauri::command]
fn take_pending_open_file(state: tauri::State<'_, PendingOpenFile>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[tauri::command]
fn take_pending_open_folder(state: tauri::State<'_, PendingOpenFolder>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[tauri::command]
fn take_pending_stdin(state: tauri::State<'_, PendingStdin>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[tauri::command]
async fn open_mini_preview(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("mini-preview") {
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        let _ = app.emit("mini-preview-opened", ());
        return Ok(());
    }
    let win = tauri::WebviewWindowBuilder::new(
        &app,
        "mini-preview",
        tauri::WebviewUrl::App("index.html?mini=1".into()),
    )
    .title("Tildex Mini Preview")
    .inner_size(520.0, 640.0)
    .always_on_top(true)
    .build()
    .map_err(|e| e.to_string())?;
    let app_clone = app.clone();
    win.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            let _ = app_clone.emit("mini-preview-closed", ());
        }
    });
    let _ = app.emit("mini-preview-opened", ());
    Ok(())
}

fn parse_deep_link(arg: &str) -> Option<(bool, String)> {
    // Handles `tildex://open?path=...` or `tildex://folder?path=...`
    let rest = arg.strip_prefix("tildex://")?;
    let (route, query) = rest.split_once('?').unwrap_or((rest, ""));
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "path" {
                let decoded = v
                    .replace("%20", " ")
                    .replace("%5C", "\\")
                    .replace("%2F", "/")
                    .replace("%3A", ":");
                let is_dir = route.trim_end_matches('/') == "folder" || Path::new(&decoded).is_dir();
                return Some((is_dir, decoded));
            }
        }
    }
    None
}

fn resolve_cli_path(arg: &str, base_dir: Option<&Path>) -> Option<PathBuf> {
    if arg.is_empty() || arg.starts_with('-') {
        return None;
    }
    let raw = Path::new(arg);
    let candidate = if raw.is_absolute() {
        raw.to_path_buf()
    } else if let Some(cwd) = base_dir {
        cwd.join(raw)
    } else {
        std::env::current_dir().ok()?.join(raw)
    };
    if !candidate.exists() {
        return None;
    }
    Some(std::fs::canonicalize(&candidate).unwrap_or(candidate))
}

fn strip_win_verbatim(p: PathBuf) -> String {
    let s = p.to_string_lossy().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if std::env::args().skip(1).any(|a| a == "--portable") {
        fs::enable_portable_mode();
    }
    let approved_paths = fs::commands::ApprovedPaths::new();
    approved_paths.seed_recent_files();

    tauri::Builder::default()
        .manage(PendingOpenFile(Mutex::new(None)))
        .manage(PendingOpenFolder(Mutex::new(None)))
        .manage(PendingStdin(Mutex::new(None)))
        .manage(approved_paths)
        .manage(os::ApprovedUpdateState::default())
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let cwd_path = PathBuf::from(&cwd);
            let approved = app.state::<fs::commands::ApprovedPaths>();
            for arg in argv.into_iter().skip(1) {
                if let Some((is_dir, path_str)) = parse_deep_link(&arg) {
                    if is_dir {
                        let _ = approved.set_workspace(Some(&path_str));
                        let _ = app.asset_protocol_scope().allow_directory(&path_str, true);
                        let _ = app.emit("open-folder-arg", OpenPathPayload { path: path_str });
                    } else {
                        let _ = approved.approve_file(&path_str);
                        if let Some(parent) = Path::new(&path_str).parent() {
                            let _ = app.asset_protocol_scope().allow_directory(parent, false);
                        }
                        let _ = app.emit("open-file-arg", OpenPathPayload { path: path_str });
                    }
                } else if let Some(resolved) = resolve_cli_path(&arg, Some(&cwd_path)) {
                    let is_dir = resolved.is_dir();
                    let path_str = strip_win_verbatim(resolved);
                    if is_dir {
                        let _ = approved.set_workspace(Some(&path_str));
                        let _ = app.asset_protocol_scope().allow_directory(&path_str, true);
                        let _ = app.emit("open-folder-arg", OpenPathPayload { path: path_str });
                    } else {
                        let _ = approved.approve_file(&path_str);
                        if let Some(parent) = Path::new(&path_str).parent() {
                            let _ = app.asset_protocol_scope().allow_directory(parent, false);
                        }
                        let _ = app.emit("open-file-arg", OpenPathPayload { path: path_str });
                    }
                }
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            // Startup file/folder/stdin/mini-window args
            take_pending_open_file,
            take_pending_open_folder,
            take_pending_stdin,
            open_mini_preview,
            // Render commands
            render::commands::render_markdown,
            render::commands::render_blocks,
            render::commands::clear_doc_cache,
            // File system commands
            fs::commands::set_approved_workspace,
            fs::commands::approve_path,
            fs::commands::read_file,
            fs::commands::write_file,
            fs::commands::save_recovery,
            fs::commands::read_recovery,
            fs::commands::delete_recovery,
            fs::commands::list_directory,
            fs::commands::get_recent_files,
            fs::commands::add_recent_file,
            fs::commands::watch_file,
            fs::commands::unwatch_all,
            fs::commands::list_markdown_files,
            fs::commands::create_file,
            fs::commands::create_directory,
            fs::commands::rename_path,
            fs::commands::delete_path,
            fs::commands::save_image_asset,
            fs::commands::import_image_asset,
            fs::commands::trash_path,
            fs::commands::list_trash,
            fs::commands::restore_trash_item,
            fs::commands::empty_trash,
            // Version history commands
            fs::history::save_snapshot,
            fs::history::list_snapshots,
            fs::history::get_snapshot_diff,
            // Search & workspace index commands
            search::commands::find_in_folder,
            search::commands::build_workspace_index,
            // Git commands
            git::commands::git_status,
            git::commands::git_init,
            git::commands::git_diff,
            git::commands::git_stage,
            git::commands::git_unstage,
            git::commands::git_commit,
            git::commands::git_branches,
            git::commands::git_checkout,
            git::commands::git_fetch,
            git::commands::git_pull,
            git::commands::git_push,
            // Export & Import commands
            export::commands::export_html,
            export::commands::render_html_body,
            export::formats::export_latex,
            export::formats::export_docx,
            export::formats::export_epub,
            export::formats::export_static_site,
            export::formats::import_document,
            // OS integration commands
            os::is_context_menu_registered,
            os::register_context_menu,
            os::unregister_context_menu,
            os::check_github_update,
            os::download_and_install_update,
            os::ai_chat_completion,
            os::reveal_in_explorer,
            os::get_executable_path,
            os::export_webview_pdf,
        ])
        .setup(|app| {
            // Ensure Windows taskbar & Alt+Tab show the Tildex icon reliably even with `decorations: false`
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
                    let _ = window.set_icon(icon);
                } else if let Some(icon) = app.default_window_icon().cloned() {
                    let _ = window.set_icon(icon);
                }
            }

            // Handle CLI args (`tildex .`, `tildex file.md`, `tildex -` stdin pipe, `tildex://open?path=...`)
            let args: Vec<String> = std::env::args().collect();
            let mut startup_files: Vec<String> = Vec::new();
            let mut startup_folder: Option<String> = None;

            if args.iter().skip(1).any(|a| a == "-") && !std::io::stdin().is_terminal() {
                let mut stdin_buf = String::new();
                if std::io::stdin().read_to_string(&mut stdin_buf).is_ok() && !stdin_buf.is_empty() {
                    if let Ok(mut guard) = app.state::<PendingStdin>().0.lock() {
                        *guard = Some(stdin_buf);
                    }
                }
            }

            for arg in args.into_iter().skip(1) {
                if let Some((is_dir, path_str)) = parse_deep_link(&arg) {
                    if is_dir {
                        startup_folder = Some(path_str);
                    } else {
                        startup_files.push(path_str);
                    }
                } else if let Some(resolved) = resolve_cli_path(&arg, None) {
                    let is_dir = resolved.is_dir();
                    let path_str = strip_win_verbatim(resolved);
                    if is_dir {
                        startup_folder = Some(path_str);
                    } else {
                        startup_files.push(path_str);
                    }
                }
            }

            if let Some(folder_path) = &startup_folder {
                let approved = app.state::<fs::commands::ApprovedPaths>();
                let _ = approved.set_workspace(Some(folder_path));
                let _ = app.asset_protocol_scope().allow_directory(folder_path, true);
                if let Ok(mut pending) = app.state::<PendingOpenFolder>().0.lock() {
                    *pending = Some(folder_path.clone());
                }
            }
            if let Some(first_file) = startup_files.first() {
                let approved = app.state::<fs::commands::ApprovedPaths>();
                for sf in &startup_files {
                    let _ = approved.approve_file(sf);
                    if let Some(parent) = Path::new(sf).parent() {
                        let _ = app.asset_protocol_scope().allow_directory(parent, false);
                    }
                }
                if let Ok(mut pending) = app.state::<PendingOpenFile>().0.lock() {
                    *pending = Some(first_file.clone());
                }
            }

            if startup_folder.is_some() || !startup_files.is_empty() {
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                    if let Some(folder) = startup_folder {
                        let _ = app_handle.emit("open-folder-arg", OpenPathPayload { path: folder });
                    }
                    for path in startup_files {
                        let _ = app_handle.emit("open-file-arg", OpenPathPayload { path });
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Tildex");
}
