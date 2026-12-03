pub mod commands;
pub mod history;
pub mod watcher;

use std::fs as stdfs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static PORTABLE_MODE: AtomicBool = AtomicBool::new(false);

/// Force portable mode (e.g. when `--portable` is passed on the CLI).
pub fn enable_portable_mode() {
    PORTABLE_MODE.store(true, Ordering::Relaxed);
}

/// Detect whether Tildex runs in portable mode (`--portable` flag or `portable.txt` next to the executable).
pub fn is_portable_mode() -> bool {
    if PORTABLE_MODE.load(Ordering::Relaxed) {
        return true;
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("portable.txt")))
        .is_some_and(|marker| marker.exists())
}

fn resolve_data_dir(portable: bool, exe_dir: Option<&Path>, config_dir: Option<&Path>) -> Result<PathBuf, String> {
    if portable {
        if let Some(dir) = exe_dir {
            return Ok(dir.join("data"));
        }
    }
    config_dir
        .map(|p| p.join("tildex"))
        .ok_or_else(|| "Unable to locate config directory".to_string())
}

/// Shared application data directory for `recent.json`, Trash, and local history snapshots.
/// Resolves to `<exe_dir>/data/` in portable mode or `<config_dir>/tildex/` otherwise.
pub fn app_data_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(|p| p.parent());
    let cfg = dirs_next::config_dir();
    resolve_data_dir(is_portable_mode(), exe_dir, cfg.as_deref())
}

/// Atomic write: write to a temp file, then rename.
/// This prevents data loss if the process is killed mid-write.
pub fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    let tmp_path = parent.join(format!(
        ".tildex_tmp_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos()
    ));

    stdfs::write(&tmp_path, content.as_bytes())?;
    stdfs::rename(&tmp_path, path)?;
    Ok(())
}

/// Returns the path to the recovery file for a given document path.
pub fn recovery_path(file_path: &str) -> String {
    let path = Path::new(file_path);
    let parent = path
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".".to_string());
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "untitled".to_string());
    format!("{}/.tildex_recovery_{}.md", parent, stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_data_dir_portable_vs_standard() {
        let exe = Path::new("C:\\Portable\\Tildex");
        let cfg = Path::new("C:\\Users\\test\\AppData\\Roaming");
        assert_eq!(
            resolve_data_dir(true, Some(exe), Some(cfg)).unwrap(),
            PathBuf::from("C:\\Portable\\Tildex\\data")
        );
        assert_eq!(
            resolve_data_dir(false, Some(exe), Some(cfg)).unwrap(),
            PathBuf::from("C:\\Users\\test\\AppData\\Roaming\\tildex")
        );
    }
}
