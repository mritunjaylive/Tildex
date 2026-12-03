use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs as stdfs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use tauri::{command, AppHandle, Manager, State};

use super::{atomic_write, recovery_path, watcher};

#[derive(Default)]
struct ApprovedPathsInner {
    workspace_root: Option<PathBuf>,
    approved_dirs: HashSet<PathBuf>,
    approved_files: HashSet<PathBuf>,
}

/// Thread-safe registry of filesystem boundaries explicitly opened or approved by the user/app.
pub struct ApprovedPaths {
    inner: Mutex<ApprovedPathsInner>,
}

impl Default for ApprovedPaths {
    fn default() -> Self {
        Self::new()
    }
}

fn strip_verbatim_prefix(p: PathBuf) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let s = p.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
    }
    p
}

fn canonicalize_allowing_new_leaf(path: &Path, allow_new_leaf: bool) -> Result<PathBuf, String> {
    if path.exists() {
        return stdfs::canonicalize(path)
            .map(strip_verbatim_prefix)
            .map_err(|e| format!("Invalid path '{}': {e}", path.display()));
    }
    if !allow_new_leaf {
        return Err(format!("Path does not exist: {}", path.display()));
    }

    let mut pending_segments: Vec<std::ffi::OsString> = Vec::new();
    let mut cursor = path;
    while !cursor.exists() {
        let name = cursor
            .file_name()
            .ok_or_else(|| format!("Cannot resolve parent directory for '{}'", path.display()))?;
        pending_segments.push(name.to_os_string());
        cursor = cursor
            .parent()
            .ok_or_else(|| format!("Cannot resolve parent directory for '{}'", path.display()))?;
    }

    let mut base = stdfs::canonicalize(cursor)
        .map(strip_verbatim_prefix)
        .map_err(|e| format!("Invalid parent path '{}': {e}", cursor.display()))?;
    for seg in pending_segments.into_iter().rev() {
        base.push(seg);
    }
    Ok(base)
}

impl ApprovedPaths {
    pub fn new() -> Self {
        let mut inner = ApprovedPathsInner::default();
        if let Ok(tildex_data) = super::app_data_dir() {
            if let Ok(canon) = canonicalize_allowing_new_leaf(&tildex_data, true) {
                inner.approved_dirs.insert(canon);
            }
        }
        let temp_assets = std::env::temp_dir().join("tildex-assets");
        if let Ok(canon) = canonicalize_allowing_new_leaf(&temp_assets, true) {
            inner.approved_dirs.insert(canon);
        }
        Self {
            inner: Mutex::new(inner),
        }
    }

    /// Create an isolated `ApprovedPaths` bound strictly to a single workspace folder (no global app-data/temp dirs).
    pub fn for_workspace_only(folder: &str) -> Result<Self, String> {
        let pb = PathBuf::from(folder.trim());
        if pb.as_os_str().is_empty() || pb.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("Workspace path is invalid or contains '..'.".to_string());
        }
        let canon = canonicalize_allowing_new_leaf(&pb, false)?;
        if !canon.is_dir() {
            return Err(format!("Workspace path is not a directory: {}", canon.display()));
        }
        let inner = ApprovedPathsInner {
            workspace_root: Some(canon),
            approved_dirs: HashSet::new(),
            approved_files: HashSet::new(),
        };
        Ok(Self {
            inner: Mutex::new(inner),
        })
    }

    pub fn workspace_root(&self) -> Option<PathBuf> {
        self.inner.lock().ok().and_then(|g| g.workspace_root.clone())
    }

    pub fn set_workspace(&self, folder: Option<&str>) -> Result<(), String> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "Failed to lock approved paths.".to_string())?;
        match folder.map(str::trim).filter(|s| !s.is_empty()) {
            Some(path_str) => {
                let pb = PathBuf::from(path_str);
                if pb.components().any(|c| matches!(c, Component::ParentDir)) {
                    return Err("Workspace path cannot contain '..'.".to_string());
                }
                let canon = canonicalize_allowing_new_leaf(&pb, false)?;
                guard.workspace_root = Some(canon);
            }
            None => {
                guard.workspace_root = None;
            }
        }
        Ok(())
    }

    pub fn approve_file(&self, path: &str) -> Result<(), String> {
        let pb = PathBuf::from(path.trim());
        if pb.as_os_str().is_empty() || pb.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("Invalid file path for approval.".to_string());
        }
        let canon = canonicalize_allowing_new_leaf(&pb, true)?;
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "Failed to lock approved paths.".to_string())?;
        guard.approved_files.insert(canon);
        Ok(())
    }

    pub fn approve_dir(&self, path: &str) -> Result<(), String> {
        let pb = PathBuf::from(path.trim());
        if pb.as_os_str().is_empty() || pb.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("Invalid directory path for approval.".to_string());
        }
        let canon = canonicalize_allowing_new_leaf(&pb, true)?;
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "Failed to lock approved paths.".to_string())?;
        guard.approved_dirs.insert(canon);
        Ok(())
    }

    pub fn seed_recent_files(&self) {
        for p in get_recent_files() {
            let pb = Path::new(&p);
            if pb.exists() && !pb.components().any(|c| matches!(c, Component::ParentDir)) {
                let _ = self.approve_file(&p);
            }
        }
    }

    pub fn validate(&self, raw: &str, allow_new_leaf: bool) -> Result<PathBuf, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return Err("Path cannot be empty or contain NUL bytes.".to_string());
        }
        let pb = PathBuf::from(trimmed);
        if pb.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("Path traversal ('..') is not allowed.".to_string());
        }
        let canon = canonicalize_allowing_new_leaf(&pb, allow_new_leaf)?;

        let guard = self
            .inner
            .lock()
            .map_err(|_| "Failed to lock approved paths.".to_string())?;

        if let Some(ref ws) = guard.workspace_root {
            if canon.starts_with(ws) {
                return Ok(canon);
            }
        }
        if guard.approved_dirs.iter().any(|dir| canon.starts_with(dir)) {
            return Ok(canon);
        }
        if guard.approved_files.contains(&canon) {
            return Ok(canon);
        }

        Err(format!(
            "Access denied: '{}' is outside the approved workspace and opened files.",
            pb.display()
        ))
    }
}

fn expand_asset_scope(app: &AppHandle, raw: &str, is_dir: bool) {
    let pb = PathBuf::from(raw.trim());
    let scope = app.asset_protocol_scope();
    if is_dir {
        let _ = scope.allow_directory(&pb, true);
    } else if let Some(parent) = pb.parent() {
        let _ = scope.allow_directory(parent, false);
    }
}

/// Set or clear the approved workspace root directory.
#[command]
pub fn set_approved_workspace(
    path: Option<String>,
    approved: State<'_, ApprovedPaths>,
    app: AppHandle,
) -> Result<(), String> {
    if let Some(ref p) = path {
        if !p.trim().is_empty() {
            expand_asset_scope(&app, p, true);
        }
    }
    approved.set_workspace(path.as_deref())
}

/// Approve an explicitly opened/dropped/saved file or directory path.
#[command]
pub fn approve_path(
    path: String,
    is_dir: Option<bool>,
    approved: State<'_, ApprovedPaths>,
    app: AppHandle,
) -> Result<(), String> {
    let dir_flag = is_dir.unwrap_or(false);
    expand_asset_scope(&app, &path, dir_flag);
    if dir_flag {
        approved.approve_dir(&path)
    } else {
        approved.approve_file(&path)
    }
}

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
pub fn read_file(path: String, approved: State<'_, ApprovedPaths>) -> Result<String, String> {
    let valid = approved.validate(&path, false)?;
    stdfs::read_to_string(&valid).map_err(|e| e.to_string())
}

/// Write content to a file atomically.
#[command]
pub fn write_file(
    path: String,
    content: String,
    approved: State<'_, ApprovedPaths>,
) -> Result<(), String> {
    let valid = approved.validate(&path, true)?;
    atomic_write(&valid, &content).map_err(|e| e.to_string())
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
pub fn list_directory(
    path: String,
    approved: State<'_, ApprovedPaths>,
) -> Result<Vec<DirEntry>, String> {
    let valid = approved.validate(&path, false)?;
    let dir = stdfs::read_dir(&valid).map_err(|e| e.to_string())?;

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
    super::app_data_dir().ok().map(|p| p.join("recent.json"))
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

/// Shared markdown collector for already-validated workspace directory paths.
pub fn collect_markdown_files(valid_folder: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    let walker = ignore::WalkBuilder::new(valid_folder)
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

/// Recursively list all markdown files under a workspace folder for fuzzy Quick Open.
#[command]
pub async fn list_markdown_files(
    folder: String,
    approved: State<'_, ApprovedPaths>,
) -> Result<Vec<String>, String> {
    let valid = approved.validate(&folder, false)?;
    tokio::task::spawn_blocking(move || collect_markdown_files(&valid))
        .await
        .map_err(|e| e.to_string())?
}

/// Create a new empty file (fails if it already exists).
#[command]
pub fn create_file(path: String, approved: State<'_, ApprovedPaths>) -> Result<(), String> {
    let pb = approved.validate(&path, true)?;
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
pub fn create_directory(path: String, approved: State<'_, ApprovedPaths>) -> Result<(), String> {
    let valid = approved.validate(&path, true)?;
    stdfs::create_dir_all(&valid).map_err(|e| e.to_string())
}

/// Rename or move a file/directory.
#[command]
pub fn rename_path(
    old_path: String,
    new_path: String,
    approved: State<'_, ApprovedPaths>,
) -> Result<(), String> {
    let valid_old = approved.validate(&old_path, false)?;
    let dest = approved.validate(&new_path, true)?;
    if dest.exists() {
        return Err(format!("Destination already exists: {new_path}"));
    }
    stdfs::rename(&valid_old, &dest).map_err(|e| e.to_string())
}

/// Delete a file or directory.
#[command]
pub fn delete_path(path: String, approved: State<'_, ApprovedPaths>) -> Result<(), String> {
    let pb = approved.validate(&path, true)?;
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
    Ok(super::app_data_dir()?.join("trash"))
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
pub fn trash_path(path: String, approved: State<'_, ApprovedPaths>) -> Result<TrashItemMeta, String> {
    let src = approved.validate(&path, false)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approved_paths_validation() {
        let base = std::env::temp_dir().join(format!("tildex_sec_test_{}", std::process::id()));
        let ws = base.join("ws");
        let outside = base.join("outside");
        let _ = stdfs::create_dir_all(&ws);
        let _ = stdfs::create_dir_all(&outside);

        let inside_file = ws.join("note.md");
        let outside_file = outside.join("secret.txt");
        let _ = stdfs::write(&inside_file, "ok");
        let _ = stdfs::write(&outside_file, "secret");

        let state = ApprovedPaths::new();
        assert!(state.validate(&inside_file.to_string_lossy(), false).is_err());

        state.set_workspace(Some(&ws.to_string_lossy())).unwrap();
        assert!(state.validate(&inside_file.to_string_lossy(), false).is_ok());
        assert!(state.validate(&ws.join("new_doc.md").to_string_lossy(), true).is_ok());
        assert!(state.validate(&outside_file.to_string_lossy(), false).is_err());

        // Path traversal must always be rejected
        let trav = format!("{}\\..\\outside\\secret.txt", ws.to_string_lossy());
        assert!(state.validate(&trav, false).is_err());

        // Approving a single external file allows only that file
        state.approve_file(&outside_file.to_string_lossy()).unwrap();
        assert!(state.validate(&outside_file.to_string_lossy(), false).is_ok());

        let _ = stdfs::remove_dir_all(&base);
    }
}
