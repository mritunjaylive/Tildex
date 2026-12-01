use pulldown_cmark::{html, Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

use super::highlighter::highlight_code;
use super::sanitizer::sanitize;

/// A top-level block in the document (paragraph, heading, code block, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Block {
    /// Index of the block in the document
    pub index: usize,
    /// Source line where this block starts (0-indexed)
    pub line_start: usize,
    /// Source line where this block ends (0-indexed)
    pub line_end: usize,
    /// Rendered HTML
    pub html: String,
}

/// A rendered block returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderedBlock {
    pub index: usize,
    pub line_start: usize,
    pub line_end: usize,
    pub html: String,
}

/// Per-document block cache: maps block index → (raw markdown source, rendered html)
type BlockCache = HashMap<usize, (String, String)>;

/// Global block cache keyed by a document id (tab id / file path hash)
static BLOCK_CACHE: once_cell::sync::Lazy<Mutex<HashMap<String, BlockCache>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(HashMap::new()));

/// Split a markdown document into top-level blocks.
/// Each block is a slice of lines corresponding to one top-level element.
fn split_into_blocks(source: &str) -> Vec<(usize, usize, String)> {
    // Returns Vec<(line_start, line_end, content)>
    let lines: Vec<&str> = source.lines().collect();
    let mut blocks: Vec<(usize, usize, String)> = Vec::new();

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];

        // Blank lines are separators — skip
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        // Detect fenced code block
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            let fence = if line.trim_start().starts_with("```") {
                "```"
            } else {
                "~~~"
            };
            let block_start = i;
            i += 1;
            while i < lines.len() {
                if lines[i].trim_start().starts_with(fence) {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let content = lines[block_start..i].join("\n");
            blocks.push((block_start, i.saturating_sub(1), content));
            continue;
        }

        // Detect ATX heading — always a single-line block
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            let hash_count = trimmed.chars().take_while(|c| *c == '#').count();
            if hash_count <= 6
                && matches!(trimmed.chars().nth(hash_count), Some(' ' | '\t') | None)
            {
                blocks.push((i, i, line.to_string()));
                i += 1;
                continue;
            }
        }

        // Detect setext heading (underline style) — consume two lines
        if i + 1 < lines.len() {
            let next = lines[i + 1].trim();
            if next.chars().all(|c| c == '=' || c == '-') && !next.is_empty() {
                let content = lines[i..=i + 1].join("\n");
                blocks.push((i, i + 1, content));
                i += 2;
                continue;
            }
        }

        // Detect ATX heading, blockquote, list item, thematic break — single logical paragraph block
        // Collect consecutive non-blank lines, breaking on fenced blocks and ATX headings
        let block_start = i;
        while i < lines.len() && !lines[i].trim().is_empty() {
            let trimmed = lines[i].trim_start();
            // Stop if this line starts a new fenced block
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                break;
            }
            // Stop if this line is an ATX heading and not the first line of this block
            if i > block_start && trimmed.starts_with('#') {
                let hash_count = trimmed.chars().take_while(|c| *c == '#').count();
                if hash_count <= 6 && matches!(trimmed.chars().nth(hash_count), Some(' ' | '\t') | None) {
                    break;
                }
            }
            i += 1;
        }
        let content = lines[block_start..i].join("\n");
        blocks.push((block_start, i.saturating_sub(1), content));
    }

    blocks
}

/// Render a single markdown snippet to HTML (with syntax highlighting)
fn render_snippet(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_SMART_PUNCTUATION);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    // Collect events, applying syntax highlighting to code blocks
    let parser = Parser::new_ext(markdown, options);
    let mut events: Vec<Event> = Vec::new();
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_lang = match &kind {
                    pulldown_cmark::CodeBlockKind::Fenced(lang) => lang.to_string(),
                    _ => String::new(),
                };
                code_buf.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                let highlighted = highlight_code(&code_buf, &code_lang);
                // Emit raw HTML for the highlighted block
                events.push(Event::Html(highlighted.into()));
                code_lang.clear();
                code_buf.clear();
            }
            Event::Text(text) if in_code_block => {
                code_buf.push_str(&text);
            }
            other => events.push(other),
        }
    }

    let mut html_output = String::new();
    html::push_html(&mut html_output, events.into_iter());
    html_output
}

/// Render the full document (first render or cache miss).
/// Returns all blocks with rendered HTML.
pub fn render_full(doc_id: &str, source: &str) -> Vec<RenderedBlock> {
    let block_sources = split_into_blocks(source);
    let mut rendered: Vec<RenderedBlock> = Vec::new();
    let mut new_cache: BlockCache = HashMap::new();

    for (idx, (line_start, line_end, content)) in block_sources.iter().enumerate() {
        let html_raw = render_snippet(content);
        let html = sanitize(&html_raw);

        new_cache.insert(idx, (content.clone(), html.clone()));
        rendered.push(RenderedBlock {
            index: idx,
            line_start: *line_start,
            line_end: *line_end,
            html,
        });
    }

    // Update cache
    if let Ok(mut cache) = BLOCK_CACHE.lock() {
        cache.insert(doc_id.to_string(), new_cache);
    }

    rendered
}

/// Incremental render — only re-renders blocks whose source has changed.
/// Returns only the changed blocks.
pub fn render_changed_blocks(doc_id: &str, source: &str) -> Vec<RenderedBlock> {
    let block_sources = split_into_blocks(source);
    let mut changed: Vec<RenderedBlock> = Vec::new();

    let mut cache_guard = match BLOCK_CACHE.lock() {
        Ok(g) => g,
        Err(_) => return render_full(doc_id, source),
    };

    let cache = cache_guard.entry(doc_id.to_string()).or_default();

    // Remove stale blocks (document got shorter)
    let new_count = block_sources.len();
    cache.retain(|k, _| *k < new_count);

    for (idx, (line_start, line_end, content)) in block_sources.iter().enumerate() {
        // Check if cached version is still valid by direct string comparison
        if let Some((cached_src, _cached_html)) = cache.get(&idx) {
            if *cached_src == *content {
                // No change — skip
                continue;
            }
        }

        // Re-render this block
        let html_raw = render_snippet(content);
        let html = sanitize(&html_raw);

        cache.insert(idx, (content.clone(), html.clone()));
        changed.push(RenderedBlock {
            index: idx,
            line_start: *line_start,
            line_end: *line_end,
            html,
        });
    }

    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_full_basic() {
        let result = render_full("test_doc", "# Hello\n\nParagraph text.");
        assert!(!result.is_empty());
        assert!(result[0].html.contains("<h1"));
    }

    #[test]
    fn test_render_incremental_no_change() {
        let source = "# Hello\n\nParagraph text.";
        render_full("incr_doc", source);
        let changed = render_changed_blocks("incr_doc", source);
        assert!(changed.is_empty(), "No blocks should have changed");
    }

    #[test]
    fn test_render_incremental_with_change() {
        let source1 = "# Hello\n\nParagraph text.";
        let source2 = "# Hello\n\nChanged paragraph.";
        render_full("change_doc", source1);
        let changed = render_changed_blocks("change_doc", source2);
        assert!(!changed.is_empty(), "Second block should have changed");
    }

    #[test]
    fn test_xss_sanitized() {
        let source = r#"<script>alert(1)</script>"#;
        let result = render_full("xss_doc", source);
        for block in &result {
            assert!(
                !block.html.contains("<script"),
                "XSS script tag should be stripped"
            );
        }
    }

    #[test]
    fn test_heading_splits_without_blank_lines() {
        let source = "# Heading 1\nParagraph text\n## Heading 2\nMore text";
        let result = render_full("heading_split_doc", source);
        assert_eq!(result.len(), 4);
        assert!(result[0].html.contains("<h1"));
        assert!(result[1].html.contains("<p"));
        assert!(result[2].html.contains("<h2"));
        assert!(result[3].html.contains("<p"));
    }
}
