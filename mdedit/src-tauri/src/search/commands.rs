use grep_regex::RegexMatcherBuilder;
use grep_searcher::sinks::UTF8;
use grep_searcher::Searcher;
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use tauri::command;

use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct WikiLinkRef {
    pub target: String,
    pub line_number: usize,
    pub line_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NoteIndexEntry {
    pub path: String,
    pub name: String,
    pub relative_path: String,
    pub tags: Vec<String>,
    pub wiki_links: Vec<WikiLinkRef>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkspaceIndex {
    pub notes: Vec<NoteIndexEntry>,
}

/// Synchronously build a lightweight index of all markdown notes, tags, and `[[wiki-links]]` in a workspace folder.
pub fn build_workspace_index_sync(folder: &str) -> Result<WorkspaceIndex, String> {
    let root = Path::new(folder);
    let mut notes: Vec<NoteIndexEntry> = Vec::new();

    let re_wiki = regex::Regex::new(r"\[\[([^\[\]\n|]+)(?:\|[^\[\]\n]+)?\]\]").map_err(|e| e.to_string())?;
    let re_tag = regex::Regex::new(r"(?:^|[\s,(])#([a-zA-Z][a-zA-Z0-9_/-]*)").map_err(|e| e.to_string())?;

    let walker = WalkBuilder::new(folder)
        .hidden(true)
        .ignore(true)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path().to_path_buf();
        if path.is_dir() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "md" && ext != "markdown" && ext != "mdown" {
            continue;
        }

        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let mut tag_set: HashSet<String> = HashSet::new();
        let mut wiki_links: Vec<WikiLinkRef> = Vec::new();
        let mut in_fence = false;
        let mut in_front_matter = false;

        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if idx == 0 && trimmed == "---" {
                in_front_matter = true;
                continue;
            }
            if in_front_matter {
                if trimmed == "---" {
                    in_front_matter = false;
                } else if let Some(rest) = trimmed.strip_prefix("tags:") {
                    for raw in rest.trim().trim_matches(|c| c == '[' || c == ']').split(',') {
                        let t = raw.trim().trim_matches(|c| c == '"' || c == '\'' || c == '#');
                        if !t.is_empty() {
                            tag_set.insert(t.to_lowercase());
                        }
                    }
                }
                continue;
            }

            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }

            for caps in re_wiki.captures_iter(line) {
                if let Some(m) = caps.get(1) {
                    let target = m.as_str().trim();
                    if !target.is_empty() && !target.eq_ignore_ascii_case("toc") {
                        wiki_links.push(WikiLinkRef {
                            target: target.to_string(),
                            line_number: idx,
                            line_text: trimmed.to_string(),
                        });
                    }
                }
            }

            // Skip ATX headings (`# Heading`) cleanly for #tags because regex requires `#tag` after space or start + letter (Wait: `# Heading` has a space, so `#tag` won't match `# Heading`!)
            for caps in re_tag.captures_iter(line) {
                if let Some(m) = caps.get(1) {
                    tag_set.insert(m.as_str().to_lowercase());
                }
            }
        }

        let mut tags: Vec<String> = tag_set.into_iter().collect();
        tags.sort();

        let file_str = path.to_string_lossy().into_owned();
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let relative_path = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| file_str.clone());

        notes.push(NoteIndexEntry {
            path: file_str,
            name,
            relative_path,
            tags,
            wiki_links,
        });

        if notes.len() >= 5000 {
            break;
        }
    }

    notes.sort_by_key(|a| a.name.to_lowercase());
    Ok(WorkspaceIndex { notes })
}

/// Build a lightweight index of all markdown notes, tags, and `[[wiki-links]]` in a workspace folder.
#[command]
pub async fn build_workspace_index(folder: String) -> Result<WorkspaceIndex, String> {
    tokio::task::spawn_blocking(move || build_workspace_index_sync(&folder))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub file: String,
    pub line_number: u64,
    pub line_text: String,
}

/// Synchronously search for a pattern across all markdown/text files in a folder.
pub fn find_in_folder_sync(
    folder: &str,
    query: &str,
    case_sensitive: bool,
    use_regex: bool,
) -> Result<Vec<SearchResult>, String> {
    if query.is_empty() {
        return Ok(vec![]);
    }

    // Escape the query if not using regex mode
    let pattern = if use_regex {
        query.to_string()
    } else {
        regex::escape(query)
    };

    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(!case_sensitive)
        .build(&pattern)
        .map_err(|e| e.to_string())?;

    let mut results: Vec<SearchResult> = Vec::new();

    let walker = WalkBuilder::new(folder)
        .hidden(false)
        .ignore(true)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path().to_path_buf();
        if path.is_dir() {
            continue;
        }

        // Search markdown and plain text files
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "md" && ext != "markdown" && ext != "mdown" && ext != "txt" {
            continue;
        }

        let file_str = path.to_string_lossy().into_owned();
        let matcher_clone = matcher.clone();

        let _ = Searcher::new().search_path(
            &matcher_clone,
            &path,
            UTF8(|line_number, line_text| {
                results.push(SearchResult {
                    file: file_str.clone(),
                    line_number,
                    line_text: line_text.trim_end().to_string(),
                });
                Ok(true)
            }),
        );

        // Limit results to avoid overwhelming the UI
        if results.len() >= 1000 {
            break;
        }
    }

    Ok(results)
}

/// Search for a pattern across all markdown files in a folder.
#[command]
pub async fn find_in_folder(
    folder: String,
    query: String,
    case_sensitive: bool,
    use_regex: bool,
) -> Result<Vec<SearchResult>, String> {
    if query.is_empty() {
        return Ok(vec![]);
    }
    tokio::task::spawn_blocking(move || {
        find_in_folder_sync(&folder, &query, case_sensitive, use_regex)
    })
    .await
    .map_err(|e| e.to_string())?
}
