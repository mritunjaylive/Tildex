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
    pub is_text: bool,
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
            let lower_name = name.to_lowercase();
            let is_markdown = !is_dir
                && (lower_name.ends_with(".md")
                    || lower_name.ends_with(".markdown")
                    || lower_name.ends_with(".mdown"));
            let is_text = !is_dir && lower_name.ends_with(".txt");

            // Skip hidden files (starting with .)
            if name.starts_with('.') {
                return None;
            }

            Some(DirEntry {
                name,
                path: entry_path,
                is_dir,
                is_markdown,
                is_text,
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

// ─── Workspace / file management & image assets ───────────────────────────────

fn is_md_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_lowercase().as_str(), "md" | "markdown" | "mdown" | "txt"))
        .unwrap_or(false)
}

/// Recursively list all markdown files under a workspace folder for fuzzy Quick Open.
#[command]
pub fn list_markdown_files(folder: String) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    let walker = ignore::WalkBuilder::new(&folder)
        .hidden(true)
        .ignore(true)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        if path.is_file() && is_md_path(path) {
            files.push(path.to_string_lossy().into_owned());
            if files.len() >= 5000 {
                break;
            }
        }
    }
    files.sort_by_key(|a| a.to_lowercase());
    Ok(files)
}

/// Create a new empty file (fails if it already exists).
#[command]
pub fn create_file(path: String) -> Result<(), String> {
    let pb = PathBuf::from(&path);
    if let Some(parent) = pb.parent() {
        stdfs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    stdfs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pb)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Create a new directory (recursively if needed).
#[command]
pub fn create_directory(path: String) -> Result<(), String> {
    stdfs::create_dir_all(&path).map_err(|e| e.to_string())
}

/// Rename or move a file/directory.
#[command]
pub fn rename_path(old_path: String, new_path: String) -> Result<(), String> {
    let dest = Path::new(&new_path);
    if dest.exists() {
        return Err(format!("Destination already exists: {new_path}"));
    }
    stdfs::rename(&old_path, dest).map_err(|e| e.to_string())
}

/// Delete a file or directory.
#[command]
pub fn delete_path(path: String) -> Result<(), String> {
    let pb = PathBuf::from(&path);
    if !pb.exists() {
        return Ok(());
    }
    if pb.is_dir() {
        stdfs::remove_dir_all(&pb).map_err(|e| e.to_string())
    } else {
        stdfs::remove_file(&pb).map_err(|e| e.to_string())
    }
}

fn resolve_assets_base(doc_path: Option<&str>, folder_path: Option<&str>) -> (PathBuf, bool) {
    if let Some(dp) = doc_path {
        if let Some(parent) = Path::new(dp).parent() {
            return (parent.to_path_buf(), true);
        }
    }
    if let Some(fp) = folder_path {
        return (PathBuf::from(fp), false);
    }
    (std::env::temp_dir().join("tildex-assets"), false)
}

/// Save raw clipboard image bytes into `<base>/assets/image-<ts>.<ext>` and return markdown path.
#[command]
pub fn save_image_asset(
    doc_path: Option<String>,
    folder_path: Option<String>,
    ext: String,
    data: Vec<u8>,
) -> Result<String, String> {
    let clean_ext = match ext.to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" => ext.to_lowercase(),
        _ => "png".to_string(),
    };

    let (base, relative_to_doc) = resolve_assets_base(doc_path.as_deref(), folder_path.as_deref());
    let assets_dir = base.join("assets");
    stdfs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;

    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let filename = format!("image-{millis}.{clean_ext}");
    let dest = assets_dir.join(&filename);
    stdfs::write(&dest, &data).map_err(|e| e.to_string())?;

    if relative_to_doc {
        Ok(format!("assets/{filename}"))
    } else {
        Ok(dest.to_string_lossy().replace('\\', "/"))
    }
}

/// Import a dropped image file into `<base>/assets/` (or reuse relative path if already inside doc dir).
#[command]
pub fn import_image_asset(
    source_path: String,
    doc_path: Option<String>,
    folder_path: Option<String>,
) -> Result<String, String> {
    let src = PathBuf::from(&source_path);
    if !src.exists() {
        return Err(format!("Source image not found: {source_path}"));
    }

    let (base, relative_to_doc) = resolve_assets_base(doc_path.as_deref(), folder_path.as_deref());
    if relative_to_doc {
        if let Ok(rel) = src.strip_prefix(&base) {
            return Ok(rel.to_string_lossy().replace('\\', "/"));
        }
    }

    let assets_dir = base.join("assets");
    stdfs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;

    let orig_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image.png");
    let mut dest = assets_dir.join(orig_name);
    let mut final_name = orig_name.to_string();

    if dest.exists() {
        let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("image");
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png");
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        final_name = format!("{stem}-{millis}.{ext}");
        dest = assets_dir.join(&final_name);
    }

    stdfs::copy(&src, &dest).map_err(|e| e.to_string())?;

    if relative_to_doc {
        Ok(format!("assets/{final_name}"))
    } else {
        Ok(dest.to_string_lossy().replace('\\', "/"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrashItemMeta {
    pub id: String,
    pub name: String,
    pub original_path: String,
    pub is_dir: bool,
    pub trashed_at_ms: u64,
}

fn trash_root() -> Result<PathBuf, String> {
    let base = dirs_next::config_dir()
        .ok_or_else(|| "Unable to locate config directory".to_string())?;
    Ok(base.join("tildex").join("trash"))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    stdfs::create_dir_all(dst)?;
    for entry in stdfs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            stdfs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn move_path_any_volume(src: &Path, dst: &Path, is_dir: bool) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        stdfs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if stdfs::rename(src, dst).is_ok() {
        return Ok(());
    }
    if is_dir {
        copy_dir_recursive(src, dst).map_err(|e| e.to_string())?;
        stdfs::remove_dir_all(src).map_err(|e| e.to_string())?;
    } else {
        stdfs::copy(src, dst).map_err(|e| e.to_string())?;
        stdfs::remove_file(src).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Move a file or directory to Tildex's recoverable Trash with metadata for Restore.
#[command]
pub fn trash_path(path: String) -> Result<TrashItemMeta, String> {
    let src = PathBuf::from(&path);
    if !src.exists() {
        return Err(format!("Path does not exist: {path}"));
    }
    let is_dir = src.is_dir();
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("item")
        .to_string();

    let root = trash_root()?;
    stdfs::create_dir_all(&root).map_err(|e| e.to_string())?;

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let id = format!("{ts}_{}", name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"));
    let item_dir = root.join(&id);
    let stored_path = item_dir.join(&name);

    move_path_any_volume(&src, &stored_path, is_dir)?;

    let meta = TrashItemMeta {
        id: id.clone(),
        name,
        original_path: path,
        is_dir,
        trashed_at_ms: ts,
    };

    let meta_file = root.join("meta.json");
    let mut items: Vec<TrashItemMeta> = stdfs::read_to_string(&meta_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    items.insert(0, meta.clone());
    let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
    stdfs::write(&meta_file, json).map_err(|e| e.to_string())?;

    Ok(meta)
}

/// List items currently in Trash (newest first).
#[command]
pub fn list_trash() -> Result<Vec<TrashItemMeta>, String> {
    let root = trash_root()?;
    let meta_file = root.join("meta.json");
    if !meta_file.exists() {
        return Ok(vec![]);
    }
    let items: Vec<TrashItemMeta> = stdfs::read_to_string(&meta_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    Ok(items)
}

/// Restore a trashed file or folder back to its original path.
#[command]
pub fn restore_trash_item(id: String) -> Result<String, String> {
    let root = trash_root()?;
    let meta_file = root.join("meta.json");
    let mut items: Vec<TrashItemMeta> = stdfs::read_to_string(&meta_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let pos = items
        .iter()
        .position(|x| x.id == id)
        .ok_or_else(|| "Trash item not found".to_string())?;
    let meta = items.remove(pos);

    let stored_path = root.join(&meta.id).join(&meta.name);
    let dest = PathBuf::from(&meta.original_path);
    if dest.exists() {
        return Err(format!("Destination already exists: {}", meta.original_path));
    }

    move_path_any_volume(&stored_path, &dest, meta.is_dir)?;
    let _ = stdfs::remove_dir_all(root.join(&meta.id));

    let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
    stdfs::write(&meta_file, json).map_err(|e| e.to_string())?;
    Ok(meta.original_path)
}

/// Permanently empty Tildex Trash.
#[command]
pub fn empty_trash() -> Result<(), String> {
    let root = trash_root()?;
    if root.exists() {
        stdfs::remove_dir_all(&root).map_err(|e| e.to_string())?;
    }
    Ok(())
}
