use serde::{Deserialize, Serialize};
use std::fs as stdfs;
use std::path::{Path, PathBuf};
use tauri::{command, AppHandle};

use super::{atomic_write, recovery_path, watcher};

#[derive(Debug, Serialize, Deserialize)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_markdown: bool,
}

/// Read a file's text content.
#[command]
pub fn read_file(path: String) -> Result<String, String> {
    stdfs::read_to_string(&path).map_err(|e| e.to_string())
}

/// Write content to a file atomically.
#[command]
pub fn write_file(path: String, content: String) -> Result<(), String> {
    atomic_write(Path::new(&path), &content).map_err(|e| e.to_string())
}

/// Save content to the recovery file for a given document.
#[command]
pub fn save_recovery(file_path: String, content: String) -> Result<(), String> {
    let rpath = recovery_path(&file_path);
    atomic_write(Path::new(&rpath), &content).map_err(|e| e.to_string())
}

/// Read the recovery file for a document, if it exists.
#[command]
pub fn read_recovery(file_path: String) -> Result<Option<String>, String> {
    let rpath = recovery_path(&file_path);
    if Path::new(&rpath).exists() {
        let content = stdfs::read_to_string(&rpath).map_err(|e| e.to_string())?;
        Ok(Some(content))
    } else {
        Ok(None)
    }
}

/// Delete the recovery file for a document.
#[command]
pub fn delete_recovery(file_path: String) -> Result<(), String> {
    let rpath = recovery_path(&file_path);
    if Path::new(&rpath).exists() {
        stdfs::remove_file(&rpath).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// List the contents of a directory (one level deep).
#[command]
pub fn list_directory(path: String) -> Result<Vec<DirEntry>, String> {
    let dir = stdfs::read_dir(&path).map_err(|e| e.to_string())?;

    let mut entries: Vec<DirEntry> = dir
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let metadata = entry.metadata().ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let entry_path = entry.path().to_string_lossy().into_owned();
            let is_dir = metadata.is_dir();
            let is_markdown = !is_dir
                && (name.ends_with(".md") || name.ends_with(".markdown") || name.ends_with(".mdown"));

            // Skip hidden files (starting with .)
            if name.starts_with('.') {
                return None;
            }

            Some(DirEntry {
                name,
                path: entry_path,
                is_dir,
                is_markdown,
            })
        })
        .collect();

    // Sort: directories first, then files, both alphabetically
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });

    Ok(entries)
}

// ─── Recent files ────────────────────────────────────────────────────────────

fn recent_files_path() -> Option<std::path::PathBuf> {
    dirs_next::config_dir().map(|p| p.join("tildex").join("recent.json"))
}

/// Return the list of recently opened file paths.
#[command]
pub fn get_recent_files() -> Vec<String> {
    let path = match recent_files_path() {
        Some(p) => p,
        None => return vec![],
    };
    if !path.exists() {
        return vec![];
    }
    let content = stdfs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str(&content).unwrap_or_default()
}

/// Add a file path to the recent files list (max 20).
#[command]
pub fn add_recent_file(file_path: String) -> Result<(), String> {
    let path = recent_files_path().ok_or("Cannot find config dir")?;
    if let Some(parent) = path.parent() {
        stdfs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut recent: Vec<String> = if path.exists() {
        let content = stdfs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        vec![]
    };

    // Move to front, deduplicate
    recent.retain(|p| p != &file_path);
    recent.insert(0, file_path);
    recent.truncate(20);

    let json = serde_json::to_string_pretty(&recent).map_err(|e| e.to_string())?;
    atomic_write(&path, &json).map_err(|e| e.to_string())?;
    Ok(())
}

// ─── File watcher ─────────────────────────────────────────────────────────────

/// Start watching a file for external changes. Emits "file-changed" to the frontend.
#[command]
pub fn watch_file(path: String, app: AppHandle) -> Result<(), String> {
    let pb = PathBuf::from(&path);
    if !pb.exists() {
        return Err(format!("File does not exist: {path}"));
    }
    watcher::watch_file(pb, app);
    Ok(())
}

/// Stop all file watchers.
#[command]
pub fn unwatch_all() {
    watcher::unwatch_all();
}
