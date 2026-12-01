use grep_regex::RegexMatcherBuilder;
use grep_searcher::sinks::UTF8;
use grep_searcher::Searcher;
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use tauri::command;

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub file: String,
    pub line_number: u64,
    pub line_text: String,
}

/// Search for a pattern across all markdown files in a folder.
#[command]
pub fn find_in_folder(
    folder: String,
    query: String,
    case_sensitive: bool,
    use_regex: bool,
) -> Result<Vec<SearchResult>, String> {
    if query.is_empty() {
        return Ok(vec![]);
    }

    // Escape the query if not using regex mode
    let pattern = if use_regex {
        query.clone()
    } else {
        regex::escape(&query)
    };

    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(!case_sensitive)
        .build(&pattern)
        .map_err(|e| e.to_string())?;

    let mut results: Vec<SearchResult> = Vec::new();

    let walker = WalkBuilder::new(&folder)
        .hidden(false)
        .ignore(true)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path().to_path_buf();
        if path.is_dir() {
            continue;
        }

        // Only search markdown files
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "md" && ext != "markdown" && ext != "mdown" {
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
