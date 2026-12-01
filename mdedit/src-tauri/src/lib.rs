mod export;
mod fs;
mod os;
mod render;
mod search;

use std::sync::Mutex;
use tauri::{Emitter, Manager};

/// Payload sent to the frontend when a file should be opened on launch
#[derive(Clone, serde::Serialize)]
struct OpenFilePayload {
    path: String,
}

/// Holds a CLI / context-menu file path passed at startup until the frontend consumes it.
struct PendingOpenFile(Mutex<Option<String>>);

#[tauri::command]
fn take_pending_open_file(state: tauri::State<'_, PendingOpenFile>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(PendingOpenFile(Mutex::new(None)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            // Startup file arg
            take_pending_open_file,
            // Render commands
            render::commands::render_markdown,
            render::commands::render_blocks,
            // File system commands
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
            // Search commands
            search::commands::find_in_folder,
            // Export commands
            export::commands::export_html,
            // OS integration commands
            os::is_context_menu_registered,
            os::register_context_menu,
            os::unregister_context_menu,
        ])
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                if let Some(window) = app.get_webview_window("main") {
                    window.open_devtools();
                }
            }

            // Handle file opened via command-line argument, OS file association, or context menu
            let args: Vec<String> = std::env::args().collect();
            if args.len() > 1 {
                let path = args[1].clone();
                if !path.starts_with('-') && std::path::Path::new(&path).exists() {
                    if let Ok(mut pending) = app.state::<PendingOpenFile>().0.lock() {
                        *pending = Some(path.clone());
                    }
                    let app_handle = app.handle().clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                        let _ = app_handle.emit("open-file-arg", OpenFilePayload { path });
                    });
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Tildex");
}
