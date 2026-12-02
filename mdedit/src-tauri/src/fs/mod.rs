pub mod commands;
pub mod history;
pub mod watcher;

use std::fs as stdfs;
use std::path::Path;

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
