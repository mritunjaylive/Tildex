use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;
use tauri::command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Debug, Serialize, Deserialize)]
pub struct GitFileEntry {
    pub path: String,
    pub status: String,
    pub staged: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GitStatusResult {
    pub git_available: bool,
    pub is_repo: bool,
    pub branch: String,
    pub entries: Vec<GitFileEntry>,
}

fn run_git(repo_path: &str, args: &[&str]) -> Result<std::process::Output, String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(repo_path);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output().map_err(|e| e.to_string())
}

#[command]
pub async fn git_status(repo_path: String) -> Result<GitStatusResult, String> {
    tokio::task::spawn_blocking(move || {
        let probe = run_git(&repo_path, &["rev-parse", "--is-inside-work-tree"]);
    let Ok(out) = probe else {
        return Ok(GitStatusResult {
            git_available: false,
            is_repo: false,
            branch: String::new(),
            entries: vec![],
        });
    };

    if !out.status.success() {
        return Ok(GitStatusResult {
            git_available: true,
            is_repo: false,
            branch: String::new(),
            entries: vec![],
        });
    }

    let status_out = run_git(&repo_path, &["status", "--porcelain=v1", "-b"])?;
    let stdout = String::from_utf8_lossy(&status_out.stdout);

    let mut branch = String::from("HEAD");
    let mut entries: Vec<GitFileEntry> = Vec::new();

    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            let b = rest.split("...").next().unwrap_or(rest).trim();
            if let Some(clean) = b.strip_prefix("No commits yet on ") {
                branch = clean.to_string();
            } else if !b.is_empty() {
                branch = b.to_string();
            }
            continue;
        }
        if line.len() < 4 {
            continue;
        }
        let x = line.as_bytes()[0] as char;
        let y = line.as_bytes()[1] as char;
        let raw_path = line[3..].trim();
        let path = raw_path
            .split(" -> ")
            .last()
            .unwrap_or(raw_path)
            .trim_matches('"')
            .to_string();

        if x != ' ' && x != '?' {
            entries.push(GitFileEntry {
                path: path.clone(),
                status: x.to_string(),
                staged: true,
            });
        }
        if y != ' ' {
            entries.push(GitFileEntry {
                path,
                status: if x == '?' && y == '?' {
                    "?".to_string()
                } else {
                    y.to_string()
                },
                staged: false,
            });
        }
    }

    Ok(GitStatusResult {
        git_available: true,
        is_repo: true,
        branch,
        entries,
    })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub fn git_init(repo_path: String) -> Result<(), String> {
    let out = run_git(&repo_path, &["init"])?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[command]
pub async fn git_diff(repo_path: String, file_path: String, staged: bool) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let args: Vec<&str> = if staged {
            vec!["diff", "--cached", "--", &file_path]
        } else {
            vec!["diff", "--", &file_path]
        };
        let out = run_git(&repo_path, &args)?;
        let diff = String::from_utf8_lossy(&out.stdout).to_string();
        if diff.is_empty() && !staged {
            // Check if untracked file and preview content
            let full = Path::new(&repo_path).join(&file_path);
            if full.is_file() {
                if let Ok(text) = std::fs::read_to_string(&full) {
                    let preview: Vec<String> = text
                        .lines()
                        .take(200)
                        .map(|l| format!("+{l}"))
                        .collect();
                    return Ok(format!("Untracked file: {file_path}\n{}", preview.join("\n")));
                }
            }
        }
        Ok(diff)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub fn git_stage(repo_path: String, path: String) -> Result<(), String> {
    let out = run_git(&repo_path, &["add", "--", &path])?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[command]
pub fn git_unstage(repo_path: String, path: String) -> Result<(), String> {
    let out = run_git(&repo_path, &["reset", "HEAD", "--", &path])?;
    if !out.status.success() {
        // Fallback for initial commit with no HEAD yet
        let out2 = run_git(&repo_path, &["rm", "--cached", "--", &path])?;
        if !out2.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
    }
    Ok(())
}

#[command]
pub async fn git_commit(repo_path: String, message: String) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("Commit message cannot be empty".to_string());
    }
    tokio::task::spawn_blocking(move || {
        let out = run_git(&repo_path, &["commit", "-m", message.trim()])?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let msg = if err.is_empty() {
                String::from_utf8_lossy(&out.stdout).trim().to_string()
            } else {
                err
            };
            return Err(msg);
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub fn git_branches(repo_path: String) -> Result<Vec<String>, String> {
    let out = run_git(&repo_path, &["branch", "--format=%(refname:short)"])?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

pub fn validate_branch_name(branch: &str) -> Result<&str, String> {
    let b = branch.trim();
    if b.is_empty() {
        return Err("Branch name cannot be empty.".to_string());
    }
    if b.starts_with('-') {
        return Err("Invalid branch name: cannot start with '-'.".to_string());
    }
    if b.starts_with('/') || b.ends_with('/') || b.starts_with('.') || b.ends_with('.') {
        return Err("Invalid branch name: invalid leading or trailing character.".to_string());
    }
    if b.ends_with(".lock") || b.contains("..") || b.contains("//") || b.contains("@{") {
        return Err("Invalid branch name: disallowed sequence.".to_string());
    }
    if b.chars().any(|c| {
        c.is_control()
            || c.is_whitespace()
            || matches!(c, '\\' | '~' | '^' | ':' | '?' | '*' | '[')
    }) {
        return Err("Invalid branch name: contains disallowed characters.".to_string());
    }
    Ok(b)
}

#[command]
pub fn git_checkout(repo_path: String, branch: String, create: bool) -> Result<(), String> {
    let valid_branch = validate_branch_name(&branch)?;
    let args = if create {
        vec!["checkout", "-b", valid_branch]
    } else {
        vec!["checkout", valid_branch]
    };
    let out = run_git(&repo_path, &args)?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[command]
pub async fn git_fetch(repo_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let out = run_git(&repo_path, &["fetch"])?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok("Fetched remote refs".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub async fn git_pull(repo_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let out = run_git(&repo_path, &["pull"])?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub async fn git_push(repo_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let out = run_git(&repo_path, &["push"])?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok("Pushed commits to remote".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_branch_name() {
        assert_eq!(validate_branch_name("main"), Ok("main"));
        assert_eq!(validate_branch_name("  feature/ui-1.0  "), Ok("feature/ui-1.0"));
        assert!(validate_branch_name("").is_err());
        assert!(validate_branch_name("--upload-pack=evil").is_err());
        assert!(validate_branch_name("-f").is_err());
        assert!(validate_branch_name("a..b").is_err());
        assert!(validate_branch_name("foo bar").is_err());
        assert!(validate_branch_name("bad@{1}").is_err());
    }
}
