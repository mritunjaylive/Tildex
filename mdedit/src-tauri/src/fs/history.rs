use serde::{Deserialize, Serialize};
use std::fs as stdfs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    pub id: String,
    pub timestamp_ms: u64,
    pub size_bytes: usize,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: String, // "equal" | "insert" | "delete"
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffResult {
    pub snapshot_content: String,
    pub diff_lines: Vec<DiffLine>,
    pub truncated: bool,
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn snapshot_dir(file_path: &str) -> Result<PathBuf, String> {
    let base = dirs_next::config_dir()
        .ok_or_else(|| "Unable to locate config directory".to_string())?;
    Ok(base.join("tildex").join("history").join(fnv1a_hex(file_path)))
}

fn read_meta_list(dir: &Path) -> Vec<SnapshotMeta> {
    let meta_path = dir.join("meta.json");
    stdfs::read_to_string(&meta_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<SnapshotMeta>>(&s).ok())
        .unwrap_or_default()
}

fn write_meta_list(dir: &Path, items: &[SnapshotMeta]) -> Result<(), String> {
    let meta_path = dir.join("meta.json");
    let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    stdfs::write(&meta_path, json).map_err(|e| e.to_string())
}

/// Save a local file snapshot (skipping duplicate identical saves, keeping up to 30 versions).
#[command]
pub fn save_snapshot(file_path: String, content: String) -> Result<Option<SnapshotMeta>, String> {
    let dir = snapshot_dir(&file_path)?;
    stdfs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let mut list = read_meta_list(&dir);
    if let Some(latest) = list.first() {
        let latest_path = dir.join(format!("{}.md", latest.id));
        if let Ok(prev) = stdfs::read_to_string(&latest_path) {
            if prev == content {
                return Ok(None);
            }
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let id = format!("{ts}");
    let snap_path = dir.join(format!("{id}.md"));
    stdfs::write(&snap_path, content.as_bytes()).map_err(|e| e.to_string())?;

    let meta = SnapshotMeta {
        id,
        timestamp_ms: ts,
        size_bytes: content.len(),
        line_count: content.lines().count().max(1),
    };

    list.insert(0, meta.clone());
    while list.len() > 30 {
        if let Some(old) = list.pop() {
            let _ = stdfs::remove_file(dir.join(format!("{}.md", old.id)));
        }
    }
    write_meta_list(&dir, &list)?;
    Ok(Some(meta))
}

/// List local history snapshots for a file (newest first).
#[command]
pub fn list_snapshots(file_path: String) -> Result<Vec<SnapshotMeta>, String> {
    let dir = snapshot_dir(&file_path)?;
    if !dir.exists() {
        return Ok(vec![]);
    }
    Ok(read_meta_list(&dir))
}

/// Compute line-by-line diff between a stored snapshot and current document content.
#[command]
pub async fn get_snapshot_diff(
    file_path: String,
    snapshot_id: String,
    current_content: String,
) -> Result<SnapshotDiffResult, String> {
    tokio::task::spawn_blocking(move || {
        let dir = snapshot_dir(&file_path)?;
    let snap_path = dir.join(format!("{snapshot_id}.md"));
    let snapshot_content = stdfs::read_to_string(&snap_path).map_err(|e| e.to_string())?;

    let old_lines: Vec<&str> = snapshot_content.lines().collect();
    let new_lines: Vec<&str> = current_content.lines().collect();

    // Guard DP memory for very large files (> 1800 lines on either side)
    if old_lines.len() * new_lines.len() > 1_200_000 {
        let mut diff_lines = Vec::new();
        for (i, line) in old_lines.iter().enumerate() {
            diff_lines.push(DiffLine {
                kind: "delete".to_string(),
                old_line: Some(i + 1),
                new_line: None,
                text: (*line).to_string(),
            });
        }
        for (i, line) in new_lines.iter().enumerate() {
            diff_lines.push(DiffLine {
                kind: "insert".to_string(),
                old_line: None,
                new_line: Some(i + 1),
                text: (*line).to_string(),
            });
        }
        return Ok(SnapshotDiffResult {
            snapshot_content,
            diff_lines,
            truncated: true,
        });
    }

    let n = old_lines.len();
    let m = new_lines.len();
    let mut dp = vec![vec![0usize; m + 1]; n + 1];

    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if old_lines[i] == new_lines[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut diff_lines = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if old_lines[i] == new_lines[j] {
            diff_lines.push(DiffLine {
                kind: "equal".to_string(),
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: old_lines[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            diff_lines.push(DiffLine {
                kind: "delete".to_string(),
                old_line: Some(i + 1),
                new_line: None,
                text: old_lines[i].to_string(),
            });
            i += 1;
        } else {
            diff_lines.push(DiffLine {
                kind: "insert".to_string(),
                old_line: None,
                new_line: Some(j + 1),
                text: new_lines[j].to_string(),
            });
            j += 1;
        }
    }
    while i < n {
        diff_lines.push(DiffLine {
            kind: "delete".to_string(),
            old_line: Some(i + 1),
            new_line: None,
            text: old_lines[i].to_string(),
        });
        i += 1;
    }
    while j < m {
        diff_lines.push(DiffLine {
            kind: "insert".to_string(),
            old_line: None,
            new_line: Some(j + 1),
            text: new_lines[j].to_string(),
        });
        j += 1;
    }

    Ok(SnapshotDiffResult {
        snapshot_content,
        diff_lines,
        truncated: false,
    })
    })
    .await
    .map_err(|e| e.to_string())?
}
