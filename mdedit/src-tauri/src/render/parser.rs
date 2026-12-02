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

/// Per-document block cache: tracks abbreviation fingerprint + maps block index -> (raw markdown source, rendered html)
#[derive(Default)]
struct DocBlockCache {
    abbr_fingerprint: u64,
    blocks: HashMap<usize, (String, String)>,
}

/// Global block cache keyed by a document id (tab id / file path hash)
static BLOCK_CACHE: once_cell::sync::Lazy<Mutex<HashMap<String, DocBlockCache>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(HashMap::new()));

fn fingerprint_abbrs(abbrs: &HashMap<String, String>) -> u64 {
    if abbrs.is_empty() {
        return 0;
    }
    let mut pairs: Vec<(&str, &str)> = abbrs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    pairs.sort_unstable();
    let mut hash: u64 = 0xcbf29ce484222325;
    for (k, v) in pairs {
        for b in k.as_bytes().iter().chain([0xff].iter()).chain(v.as_bytes().iter()) {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xfe;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Evict cached blocks when a document tab closes to avoid unbounded memory growth.
pub fn clear_doc_cache(doc_id: &str) {
    if let Ok(mut cache) = BLOCK_CACHE.lock() {
        cache.remove(doc_id);
    }
}

/// Split a markdown document into top-level blocks.
/// Each block is a slice of lines corresponding to one top-level element.
fn split_into_blocks(source: &str) -> Vec<(usize, usize, String)> {
    // Returns Vec<(line_start, line_end, content)>
    let lines: Vec<&str> = source.lines().collect();
    let mut blocks: Vec<(usize, usize, String)> = Vec::new();

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];

        // Skip leading YAML frontmatter (`--- ... ---` at start of document)
        if i == 0 && line.trim() == "---" {
            if let Some(end_rel) = lines[1..].iter().position(|l| l.trim() == "---" || l.trim() == "...") {
                let end_idx = 1 + end_rel;
                let fm_lines = &lines[1..end_idx];
                let looks_like_yaml = !fm_lines.is_empty()
                    && fm_lines.iter().any(|l| {
                        let t = l.trim();
                        !t.is_empty() && t.contains(':') && !t.starts_with('#')
                    });
                if looks_like_yaml {
                    i = end_idx + 1;
                    continue;
                }
            }
        }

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

        // Detect collapsible details block (`::: details ...`)
        if line.trim_start().starts_with(":::") {
            let block_start = i;
            i += 1;
            while i < lines.len() {
                if lines[i].trim() == ":::" {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let content = lines[block_start..i].join("\n");
            blocks.push((block_start, i.saturating_sub(1), content));
            continue;
        }

        // Detect multi-line display math block (`$$ ... $$`)
        if line.trim_start().starts_with("$$") {
            let block_start = i;
            let trimmed = line.trim();
            // Check if single-line `$$ expr $$`
            let single_line = trimmed.len() > 4 && trimmed.ends_with("$$");
            i += 1;
            if !single_line {
                while i < lines.len() {
                    if lines[i].trim_start().starts_with("$$") {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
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
            // Stop if this line starts a new fenced, collapsible, or display-math block
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") || trimmed.starts_with(":::") || trimmed.starts_with("$$") {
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

/// Convert heading plain text into a GitHub-style anchor slug.
pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut prev_hyphen = false;
    for ch in text.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_hyphen = false;
        } else if (lower.is_whitespace() || lower == '-' || lower == '_')
            && !slug.is_empty()
            && !prev_hyphen
        {
            slug.push('-');
            prev_hyphen = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "section".to_string()
    } else {
        slug
    }
}

fn escape_html_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Parse `[!KIND]` prefix from the opening text of a callout blockquote.
fn parse_callout_marker(text: &str) -> Option<(&'static str, &'static str, &str)> {
    let trimmed = text.trim_start();
    let markers: [(&str, &str, &str); 5] = [
        ("[!NOTE]", "note", "Note"),
        ("[!TIP]", "tip", "Tip"),
        ("[!IMPORTANT]", "important", "Important"),
        ("[!WARNING]", "warning", "Warning"),
        ("[!CAUTION]", "caution", "Caution"),
    ];
    for (tag, kind, title) in markers {
        if trimmed.len() >= tag.len() && trimmed[..tag.len()].eq_ignore_ascii_case(tag) {
            let after = &trimmed[tag.len()..];
            if after.is_empty()
                || after.starts_with(char::is_whitespace)
                || after.starts_with('\n')
            {
                let rest = after.trim_start_matches(' ');
                return Some((kind, title, rest));
            }
        }
    }
    None
}

/// If a sequence of inner blockquote events starts with `[!NOTE|TIP|IMPORTANT|WARNING|CAUTION]`,
/// render it as a styled `.callout` HTML fragment; otherwise return `None`.
fn try_render_callout(inner: &[Event<'_>]) -> Option<String> {
    if !matches!(inner.first(), Some(Event::Start(Tag::Paragraph))) {
        return None;
    }
    let text_idx = match inner.get(1) {
        Some(Event::Text(t)) if parse_callout_marker(t).is_some() => 1,
        _ => return None,
    };

    let (kind, title, remainder) = match &inner[text_idx] {
        Event::Text(t) => parse_callout_marker(t)?,
        _ => return None,
    };

    let mut body_events: Vec<Event<'_>> = Vec::with_capacity(inner.len());
    let mut skip_empty_first_para = false;
    let iter = inner.iter().cloned().enumerate();

    // Check if first paragraph only held the `[!KIND]` marker (+ optional SoftBreak)
    if remainder.is_empty() {
        if let Some((_, Event::End(TagEnd::Paragraph))) = inner.get(2).map(|e| (2, e)) {
            skip_empty_first_para = true;
        }
    }

    if skip_empty_first_para {
        // Drop Start(Paragraph), Text("[!KIND]"), End(Paragraph)
        for (idx, ev) in iter {
            if idx <= 2 {
                continue;
            }
            body_events.push(ev);
        }
    } else {
        let mut drop_next_softbreak = false;
        for (idx, ev) in iter {
            if idx == text_idx {
                if !remainder.is_empty() {
                    body_events.push(Event::Text(remainder.to_string().into()));
                } else {
                    drop_next_softbreak = true;
                }
                continue;
            }
            if drop_next_softbreak {
                drop_next_softbreak = false;
                if matches!(ev, Event::SoftBreak | Event::HardBreak) {
                    continue;
                }
            }
            body_events.push(ev);
        }
    }

    let mut body_html = String::new();
    html::push_html(&mut body_html, body_events.into_iter());

    Some(format!(
        r#"<div class="callout callout-{kind}" data-callout="{kind}"><p class="callout-title"><span class="callout-badge">{title}</span></p>{body_html}</div>"#
    ))
}

fn escape_html_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn emoji_shortcode(code: &str) -> Option<&'static str> {
    match code {
        "smile" | "slightly_smiling_face" => Some("😊"),
        "grin" | "grinning" => Some("😀"),
        "joy" => Some("😂"),
        "wink" => Some("😉"),
        "thinking" => Some("🤔"),
        "sunglasses" => Some("😎"),
        "rocket" => Some("🚀"),
        "sparkles" => Some("✨"),
        "fire" => Some("🔥"),
        "star" => Some("⭐"),
        "heart" => Some("❤️"),
        "thumbsup" | "+1" => Some("👍"),
        "thumbsdown" | "-1" => Some("👎"),
        "clap" => Some("👏"),
        "wave" => Some("👋"),
        "eyes" => Some("👀"),
        "tada" | "party" => Some("🎉"),
        "check" | "white_check_mark" => Some("✅"),
        "x" | "cross_mark" => Some("❌"),
        "warning" => Some("⚠️"),
        "info" | "information_source" => Some("ℹ️"),
        "bulb" | "idea" => Some("💡"),
        "memo" | "note" => Some("📝"),
        "book" => Some("📖"),
        "bookmark" => Some("🔖"),
        "bug" => Some("🐛"),
        "wrench" => Some("🔧"),
        "hammer" => Some("🔨"),
        "gear" => Some("⚙️"),
        "lock" => Some("🔒"),
        "unlock" => Some("🔓"),
        "key" => Some("🔑"),
        "pin" | "pushpin" => Some("📌"),
        "link" => Some("🔗"),
        "calendar" => Some("📅"),
        "clock" => Some("🕒"),
        "bell" => Some("🔔"),
        "zap" => Some("⚡"),
        "coffee" => Some("☕"),
        "trophy" => Some("🏆"),
        "target" => Some("🎯"),
        "folder" => Some("📁"),
        "file" | "page_facing_up" => Some("📄"),
        "search" | "mag" => Some("🔍"),
        "checkered_flag" => Some("🏁"),
        "100" => Some("💯"),
        _ => None,
    }
}

fn extract_abbreviations(source: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut in_fence = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("*[") {
            if let Some((abbr, def)) = rest.split_once("]:") {
                let key = abbr.trim();
                let val = def.trim();
                if !key.is_empty() && !val.is_empty() {
                    map.insert(key.to_string(), val.to_string());
                }
            }
        }
    }
    map
}

fn is_abbr_def_block(snippet: &str) -> bool {
    let mut any_def = false;
    for line in snippet.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("*[") {
            if let Some((abbr, def)) = rest.split_once("]:") {
                if !abbr.trim().is_empty() && !def.trim().is_empty() {
                    any_def = true;
                    continue;
                }
            }
        }
        return false;
    }
    any_def
}

fn apply_abbreviations_to_plain(plain: &str, abbrs: &HashMap<String, String>) -> Vec<Event<'static>> {
    if abbrs.is_empty() || plain.is_empty() {
        return vec![Event::Text(plain.to_string().into())];
    }
    let mut keys: Vec<&String> = abbrs.keys().collect();
    keys.sort_by_key(|a| std::cmp::Reverse(a.len()));

    let mut out: Vec<Event<'static>> = Vec::new();
    let bytes = plain.as_bytes();
    let mut i = 0;
    let mut last = 0;

    while i < bytes.len() {
        // Check word boundary before i
        let prev_is_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if !prev_is_word {
            let slice = &plain[i..];
            let mut matched_key: Option<&str> = None;
            for k in &keys {
                if slice.starts_with(k.as_str()) {
                    let after_idx = i + k.len();
                    let next_is_word = after_idx < bytes.len()
                        && (bytes[after_idx].is_ascii_alphanumeric() || bytes[after_idx] == b'_');
                    if !next_is_word {
                        matched_key = Some(k.as_str());
                        break;
                    }
                }
            }
            if let Some(key) = matched_key {
                if i > last {
                    out.push(Event::Text(plain[last..i].to_string().into()));
                }
                let title = abbrs.get(key).map(|s| s.as_str()).unwrap_or("");
                out.push(Event::Html(
                    format!(
                        r#"<abbr title="{}">{}</abbr>"#,
                        escape_html_attr(title),
                        escape_html_text(key)
                    )
                    .into(),
                ));
                i += key.len();
                last = i;
                continue;
            }
        }
        // Advance one UTF-8 char
        let ch_len = plain[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        i += ch_len;
    }

    if last < plain.len() {
        out.push(Event::Text(plain[last..].to_string().into()));
    }
    out
}

/// Expand `[[wiki-links]]`, `==highlight==`, `^sup^`, `~sub~`, `:emoji:`, and abbreviations.
fn replace_inline_extensions(text: &str, abbrs: &HashMap<String, String>) -> Vec<Event<'static>> {
    let mut out: Vec<Event<'static>> = Vec::new();
    let mut plain_buf = String::new();
    let mut rest = text;

    let flush_plain = |buf: &mut String, dest: &mut Vec<Event<'static>>| {
        if !buf.is_empty() {
            dest.extend(apply_abbreviations_to_plain(buf, abbrs));
            buf.clear();
        }
    };

    while !rest.is_empty() {
        // 1. [[wiki-link]]
        if rest.starts_with("[[") {
            let after_open = &rest[2..];
            if let Some(end) = after_open.find("]]") {
                let inner = &after_open[..end];
                if !inner.is_empty() && !inner.contains('\n') && !inner.eq_ignore_ascii_case("toc") {
                    flush_plain(&mut plain_buf, &mut out);
                    let (target_raw, label_raw) = match inner.split_once('|') {
                        Some((t, l)) => (t.trim(), l.trim()),
                        None => (inner.trim(), inner.trim()),
                    };
                    let target = if target_raw.is_empty() { label_raw } else { target_raw };
                    let label = if label_raw.is_empty() { target } else { label_raw };
                    out.push(Event::Html(
                        format!(
                            r##"<a class="wiki-link" href="#wikilink" data-wikilink="{t}">{l}</a>"##,
                            t = escape_html_attr(target),
                            l = escape_html_text(label)
                        )
                        .into(),
                    ));
                    rest = &after_open[end + 2..];
                    continue;
                }
            }
        }

        // 2. ==highlight==
        if rest.starts_with("==") {
            let after_open = &rest[2..];
            if let Some(end) = after_open.find("==") {
                let inner = &after_open[..end];
                if !inner.is_empty() && !inner.contains('\n') {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(Event::Html(format!("<mark>{}</mark>", escape_html_text(inner)).into()));
                    rest = &after_open[end + 2..];
                    continue;
                }
            }
        }

        // 3. ^superscript^
        if rest.starts_with('^') {
            let after_open = &rest[1..];
            if let Some(end) = after_open.find('^') {
                let inner = &after_open[..end];
                if !inner.is_empty() && !inner.contains('\n') && !inner.contains(' ') {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(Event::Html(format!("<sup>{}</sup>", escape_html_text(inner)).into()));
                    rest = &after_open[end + 1..];
                    continue;
                }
            }
        }

        // 4. ~subscript~ (single tilde; ~~strikethrough~~ is already handled by pulldown-cmark)
        if rest.starts_with('~') && !rest.starts_with("~~") {
            let after_open = &rest[1..];
            if let Some(end) = after_open.find('~') {
                let inner = &after_open[..end];
                if !inner.is_empty() && !inner.contains('\n') && !inner.contains(' ') {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(Event::Html(format!("<sub>{}</sub>", escape_html_text(inner)).into()));
                    rest = &after_open[end + 1..];
                    continue;
                }
            }
        }

        // 5. :emoji:
        if rest.starts_with(':') {
            let after_open = &rest[1..];
            if let Some(end) = after_open.find(':') {
                let code = &after_open[..end];
                if !code.is_empty()
                    && code.len() <= 32
                    && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '+' || c == '-')
                {
                    if let Some(emoji) = emoji_shortcode(code) {
                        flush_plain(&mut plain_buf, &mut out);
                        out.push(Event::Text(emoji.into()));
                        rest = &after_open[end + 1..];
                        continue;
                    }
                }
            }
        }

        let ch = rest.chars().next().unwrap();
        plain_buf.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    flush_plain(&mut plain_buf, &mut out);
    out
}

/// Protect `$...$` inline math and `$$...$$` display math from pulldown-cmark emphasis/escaping
/// while ignoring fenced and inline code spans.
fn protect_math_regions(source: &str) -> (String, Vec<(String, String, bool)>) {
    let mut protected = String::with_capacity(source.len());
    let mut math_items: Vec<(String, String, bool)> = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut at_line_start = true;
    let mut in_fence = false;
    let mut fence_char: u8 = b'`';
    let mut inline_ticks: usize = 0;

    while i < bytes.len() {
        let rest = &source[i..];

        // Track fenced code blocks at line start (up to 3 leading spaces)
        if at_line_start {
            let mut ws = 0;
            while i + ws < bytes.len() && bytes[i + ws] == b' ' && ws < 3 {
                ws += 1;
            }
            let after_ws = &source[i + ws..];
            if !in_fence && (after_ws.starts_with("```") || after_ws.starts_with("~~~")) {
                in_fence = true;
                fence_char = after_ws.as_bytes()[0];
            } else if in_fence
                && ((fence_char == b'`' && after_ws.starts_with("```"))
                    || (fence_char == b'~' && after_ws.starts_with("~~~")))
            {
                in_fence = false;
            }
        }

        if in_fence {
            let ch = rest.chars().next().unwrap();
            protected.push(ch);
            at_line_start = ch == '\n';
            i += ch.len_utf8();
            continue;
        }

        // Track inline code backtick spans
        if bytes[i] == b'`' {
            let mut count = 0;
            while i + count < bytes.len() && bytes[i + count] == b'`' {
                count += 1;
            }
            if inline_ticks == 0 {
                inline_ticks = count;
            } else if inline_ticks == count {
                inline_ticks = 0;
            }
            protected.push_str(&source[i..i + count]);
            i += count;
            at_line_start = false;
            continue;
        }

        if inline_ticks > 0 {
            let ch = rest.chars().next().unwrap();
            protected.push(ch);
            at_line_start = ch == '\n';
            i += ch.len_utf8();
            continue;
        }

        // Escaped dollar sign
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'$' {
            protected.push_str("\\$");
            i += 2;
            at_line_start = false;
            continue;
        }

        // Block math: $$ ... $$
        if rest.starts_with("$$") {
            let after = &source[i + 2..];
            if let Some(end_rel) = after.find("$$") {
                let inner = after[..end_rel].trim();
                if !inner.is_empty() {
                    let token = format!("TILDEXMATHBLOCK{}TOKEN", math_items.len());
                    math_items.push((token.clone(), inner.to_string(), true));
                    protected.push_str(&token);
                    i += 2 + end_rel + 2;
                    at_line_start = false;
                    continue;
                }
            }
        }

        // Inline math: $...$ (single line, not empty, not leading/trailing space)
        if bytes[i] == b'$' && !rest.starts_with("$$") {
            let after = &source[i + 1..];
            // Find next unescaped `$` before newline
            let line_end = after.find('\n').unwrap_or(after.len());
            let line_slice = &after[..line_end];
            let mut search_from = 0;
            let mut found_end: Option<usize> = None;
            while let Some(rel) = line_slice[search_from..].find('$') {
                let abs = search_from + rel;
                let escaped = abs > 0 && line_slice.as_bytes()[abs - 1] == b'\\';
                let double_next = abs + 1 < line_slice.len() && line_slice.as_bytes()[abs + 1] == b'$';
                if !escaped && !double_next {
                    found_end = Some(abs);
                    break;
                }
                search_from = abs + 1;
            }
            if let Some(end_rel) = found_end {
                let inner = &line_slice[..end_rel];
                if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                    let token = format!("TILDEXMATHINLINE{}TOKEN", math_items.len());
                    math_items.push((token.clone(), inner.trim().to_string(), false));
                    protected.push_str(&token);
                    i += 1 + end_rel + 1;
                    at_line_start = false;
                    continue;
                }
            }
        }

        let ch = rest.chars().next().unwrap();
        protected.push(ch);
        at_line_start = ch == '\n';
        i += ch.len_utf8();
    }

    (protected, math_items)
}

fn restore_math_tokens(mut html: String, math_items: Vec<(String, String, bool)>) -> String {
    for (token, tex, is_block) in math_items {
        let escaped_tex = escape_html_attr(&tex);
        let replacement = if is_block {
            format!(r#"<div class="math-block" data-tex="{escaped_tex}"></div>"#)
        } else {
            format!(r#"<span class="math-inline" data-tex="{escaped_tex}"></span>"#)
        };
        // If block math token was wrapped in <p>...</p>, unwrap cleanly for valid block div
        if is_block {
            let wrapped = format!("<p>{token}</p>");
            if html.contains(&wrapped) {
                html = html.replace(&wrapped, &replacement);
                continue;
            }
        }
        html = html.replace(&token, &replacement);
    }
    html
}

/// Render a single markdown snippet to HTML (with syntax highlighting, callouts, heading anchors, TOC, math, and extended inline syntax)
fn render_snippet_with_abbrs(markdown: &str, abbrs: &HashMap<String, String>) -> String {
    let trimmed_doc = markdown.trim();
    if trimmed_doc.eq_ignore_ascii_case("[[TOC]]") || trimmed_doc.eq_ignore_ascii_case("[TOC]") {
        return r#"<nav class="markdown-toc" data-toc="true"></nav>"#.to_string();
    }
    if is_abbr_def_block(trimmed_doc) {
        return String::new();
    }
    if trimmed_doc.starts_with(":::") {
        let mut lines = trimmed_doc.lines();
        let first = lines.next().unwrap_or(":::");
        let summary_raw = first
            .trim_start_matches(':')
            .trim()
            .strip_prefix("details")
            .map(|s| s.trim())
            .unwrap_or_else(|| first.trim_start_matches(':').trim());
        let summary = if summary_raw.is_empty() { "Details" } else { summary_raw };
        let mut collected: Vec<&str> = lines.collect();
        if collected.last().map(|l| l.trim() == ":::") == Some(true) {
            collected.pop();
        }
        let body_md = collected.join("\n");
        let body_html = render_snippet_with_abbrs(&body_md, abbrs);
        return format!(
            "<details><summary>{}</summary>{}</details>",
            escape_html_text(summary),
            body_html
        );
    }

    let (math_safe_markdown, math_items) = protect_math_regions(markdown);

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_SMART_PUNCTUATION);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    options.insert(Options::ENABLE_DEFINITION_LIST);

    // Pass 1: coalesce fragmented Text events from pulldown-cmark (e.g. `[`, `!NOTE`, `]`),
    // then apply syntax highlighting to fenced/indented code blocks, embedded media, and inline extensions
    let mut coalesced_events: Vec<Event> = Vec::new();
    for ev in Parser::new_ext(&math_safe_markdown, options) {
        if let Event::Text(t) = ev {
            if let Some(Event::Text(prev)) = coalesced_events.last_mut() {
                let mut combined = String::with_capacity(prev.len() + t.len());
                combined.push_str(prev);
                combined.push_str(&t);
                *prev = combined.into();
                continue;
            }
            coalesced_events.push(Event::Text(t));
        } else {
            coalesced_events.push(ev);
        }
    }
    let mut highlighted_events: Vec<Event> = Vec::new();
    let mut in_code_block = false;
    let mut in_link_depth: usize = 0;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut pending_media: Option<(String, String)> = None; // (url, caption)

    for event in coalesced_events {
        if let Some((ref url, ref mut caption)) = pending_media {
            match event {
                Event::Text(t) | Event::Code(t) => {
                    caption.push_str(&t);
                    continue;
                }
                Event::End(TagEnd::Image) => {
                    let lower = url.to_lowercase();
                    let cap_html = if caption.trim().is_empty() {
                        String::new()
                    } else {
                        format!("<figcaption>{}</figcaption>", escape_html_text(caption.trim()))
                    };
                    let html_frag = if lower.ends_with(".mp4") || lower.ends_with(".webm") || lower.ends_with(".mov") {
                        format!(
                            r#"<figure class="embed-media"><video controls preload="metadata" src="{}"></video>{}</figure>"#,
                            escape_html_attr(url),
                            cap_html
                        )
                    } else if lower.ends_with(".mp3") || lower.ends_with(".wav") || lower.ends_with(".ogg") || lower.ends_with(".m4a") {
                        format!(
                            r#"<figure class="embed-media"><audio controls preload="metadata" src="{}"></audio>{}</figure>"#,
                            escape_html_attr(url),
                            cap_html
                        )
                    } else {
                        format!(
                            r#"<figure class="embed-media"><iframe class="embed-pdf" src="{}" title="{}" width="100%" height="520"></iframe>{}</figure>"#,
                            escape_html_attr(url),
                            escape_html_attr(if caption.is_empty() { "Embedded document" } else { caption.trim() }),
                            cap_html
                        )
                    };
                    highlighted_events.push(Event::Html(html_frag.into()));
                    pending_media = None;
                    continue;
                }
                _ => continue,
            }
        }

        match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let lower = dest_url.to_lowercase();
                if lower.ends_with(".mp4")
                    || lower.ends_with(".webm")
                    || lower.ends_with(".mov")
                    || lower.ends_with(".mp3")
                    || lower.ends_with(".wav")
                    || lower.ends_with(".ogg")
                    || lower.ends_with(".m4a")
                    || lower.ends_with(".pdf")
                {
                    pending_media = Some((dest_url.to_string(), String::new()));
                } else {
                    highlighted_events.push(Event::Start(Tag::Image {
                        link_type: pulldown_cmark::LinkType::Inline,
                        dest_url,
                        title: "".into(),
                        id: "".into(),
                    }));
                }
            }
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
                highlighted_events.push(Event::Html(highlighted.into()));
                code_lang.clear();
                code_buf.clear();
            }
            Event::Text(text) if in_code_block => {
                code_buf.push_str(&text);
            }
            Event::Start(Tag::Link { .. }) => {
                in_link_depth += 1;
                highlighted_events.push(event);
            }
            Event::End(TagEnd::Link) => {
                in_link_depth = in_link_depth.saturating_sub(1);
                highlighted_events.push(event);
            }
            Event::Text(text) if in_link_depth == 0 => {
                highlighted_events.extend(replace_inline_extensions(&text, abbrs));
            }
            other => highlighted_events.push(other),
        }
    }

    // Pass 2: transform headings (slug id + anchor link) and top-level callout blockquotes
    let mut final_events: Vec<Event> = Vec::with_capacity(highlighted_events.len());
    let mut i = 0;
    while i < highlighted_events.len() {
        match &highlighted_events[i] {
            Event::Start(Tag::Heading { level, id, classes, .. }) => {
                let lvl = *level as usize;
                let custom_id = id.as_ref().map(|s| s.to_string());
                let class_list: Vec<String> = classes.iter().map(|c| c.to_string()).collect();

                i += 1;
                let mut inner_events: Vec<Event> = Vec::new();
                let mut plain_text = String::new();
                while i < highlighted_events.len() {
                    if matches!(highlighted_events[i], Event::End(TagEnd::Heading(_))) {
                        break;
                    }
                    match &highlighted_events[i] {
                        Event::Text(t) | Event::Code(t) => plain_text.push_str(t),
                        _ => {}
                    }
                    inner_events.push(highlighted_events[i].clone());
                    i += 1;
                }

                let slug = custom_id.unwrap_or_else(|| slugify(&plain_text));
                let esc_slug = escape_html_attr(&slug);
                let mut inner_html = String::new();
                html::push_html(&mut inner_html, inner_events.into_iter());

                let class_attr = if class_list.is_empty() {
                    String::new()
                } else {
                    format!(r#" class="{}""#, escape_html_attr(&class_list.join(" ")))
                };

                let heading_html = format!(
                    r##"<h{lvl} id="{esc_slug}"{class_attr}>{inner_html}<a class="heading-anchor" href="#{esc_slug}" aria-label="Link to heading">#</a></h{lvl}>"##
                );
                final_events.push(Event::Html(heading_html.into()));
            }
            Event::Start(Tag::BlockQuote(_)) => {
                let start_idx = i;
                let mut depth = 1usize;
                i += 1;
                let inner_start = i;
                while i < highlighted_events.len() && depth > 0 {
                    match &highlighted_events[i] {
                        Event::Start(Tag::BlockQuote(_)) => depth += 1,
                        Event::End(TagEnd::BlockQuote(_)) => depth -= 1,
                        _ => {}
                    }
                    if depth > 0 {
                        i += 1;
                    }
                }
                let inner_end = i;
                if let Some(callout_html) = try_render_callout(&highlighted_events[inner_start..inner_end]) {
                    final_events.push(Event::Html(callout_html.into()));
                } else {
                    for ev in &highlighted_events[start_idx..=inner_end.min(highlighted_events.len() - 1)] {
                        final_events.push(ev.clone());
                    }
                }
            }
            other => final_events.push(other.clone()),
        }
        i += 1;
    }

    let mut html_output = String::new();
    html::push_html(&mut html_output, final_events.into_iter());
    restore_math_tokens(html_output, math_items)
}

/// Render the full document (first render or cache miss).
/// Returns all blocks with rendered HTML.
pub fn render_full(doc_id: &str, source: &str) -> Vec<RenderedBlock> {
    let abbrs = extract_abbreviations(source);
    let abbr_fp = fingerprint_abbrs(&abbrs);
    let block_sources = split_into_blocks(source);
    let mut rendered: Vec<RenderedBlock> = Vec::new();
    let mut new_blocks: HashMap<usize, (String, String)> = HashMap::new();

    for (idx, (line_start, line_end, content)) in block_sources.iter().enumerate() {
        let html_raw = render_snippet_with_abbrs(content, &abbrs);
        let html = sanitize(&html_raw);

        new_blocks.insert(idx, (content.clone(), html.clone()));
        rendered.push(RenderedBlock {
            index: idx,
            line_start: *line_start,
            line_end: *line_end,
            html,
        });
    }

    // Update cache
    if let Ok(mut cache) = BLOCK_CACHE.lock() {
        cache.insert(
            doc_id.to_string(),
            DocBlockCache {
                abbr_fingerprint: abbr_fp,
                blocks: new_blocks,
            },
        );
    }

    rendered
}

/// Incremental render — only re-renders blocks whose source (or abbreviation definitions) changed.
/// Returns only the changed blocks.
pub fn render_changed_blocks(doc_id: &str, source: &str) -> Vec<RenderedBlock> {
    let abbrs = extract_abbreviations(source);
    let abbr_fp = fingerprint_abbrs(&abbrs);
    let block_sources = split_into_blocks(source);
    let mut changed: Vec<RenderedBlock> = Vec::new();

    let mut cache_guard = match BLOCK_CACHE.lock() {
        Ok(g) => g,
        Err(_) => return render_full(doc_id, source),
    };

    let doc_cache = cache_guard.entry(doc_id.to_string()).or_default();
    let abbrs_changed = doc_cache.abbr_fingerprint != abbr_fp;
    doc_cache.abbr_fingerprint = abbr_fp;

    // Remove stale blocks (document got shorter)
    let new_count = block_sources.len();
    doc_cache.blocks.retain(|k, _| *k < new_count);

    for (idx, (line_start, line_end, content)) in block_sources.iter().enumerate() {
        if !abbrs_changed {
            if let Some((cached_src, _cached_html)) = doc_cache.blocks.get(&idx) {
                if *cached_src == *content {
                    continue;
                }
            }
        }

        // Re-render this block
        let html_raw = render_snippet_with_abbrs(content, &abbrs);
        let html = sanitize(&html_raw);

        doc_cache.blocks.insert(idx, (content.clone(), html.clone()));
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

    #[test]
    fn test_callout_and_heading_anchor_and_toc() {
        let source = "[[TOC]]\n\n# My Section\n\n> [!NOTE]\n> Helpful note.\n";
        let result = render_full("tier2_doc", source);
        assert!(result[0].html.contains(r#"data-toc="true""#));
        assert!(result[1].html.contains(r#"id="my-section""#));
        assert!(result[1].html.contains(r#"heading-anchor"#));
        assert!(result[2].html.contains(r#"callout-note"#));
        assert!(result[2].html.contains("Helpful note."));
    }

    #[test]
    fn test_extended_markdown_batch_a() {
        let source = "*[API]: Application Programming Interface\n\nUse ==highlight== and H~2~O and x^2^ with API :rocket:\n\n::: details Click to expand\nHidden text\n:::\n\nTerm\n:   Definition text";
        let result = render_full("ext_doc", source);
        let joined: String = result.iter().map(|b| b.html.as_str()).collect();
        assert!(joined.contains("<mark>highlight</mark>"));
        assert!(joined.contains("<sub>2</sub>"));
        assert!(joined.contains("<sup>2</sup>"));
        assert!(joined.contains("<abbr title=\"Application Programming Interface\">API</abbr>"));
        assert!(joined.contains("🚀"));
        assert!(joined.contains("<details><summary>Click to expand</summary>"));
        assert!(joined.contains("<dl>"));
    }

    #[test]
    fn test_math_protection_preserves_underscores() {
        let source = "Inline $E = mc^2$ and $a_1 + b_2$.\n\n$$\n\\int_0^\\infty e^{-x^2}\\,dx\n$$\n";
        let result = render_full("math_doc", source);
        let joined: String = result.iter().map(|b| b.html.as_str()).collect();
        assert!(joined.contains(r#"class="math-inline" data-tex="E = mc^2""#));
        assert!(joined.contains(r#"class="math-inline" data-tex="a_1 + b_2""#));
        assert!(joined.contains(r#"class="math-block" data-tex="#));
        assert!(!joined.contains("<em>1"));
    }

    #[test]
    fn test_frontmatter_and_tasklist_preserved() {
        let source = "---\ntitle: Welcome to Tildex\nmode: Local-First\n---\n\n# Welcome to Tildex\n\n- [x] Done\n- [ ] Todo\n";
        let result = render_full("fm_task_doc", source);
        let joined: String = result.iter().map(|b| b.html.as_str()).collect();
        assert!(!joined.contains("<h2"));
        assert!(!joined.contains("mode: Local-First"));
        assert!(joined.contains("<h1"));
        assert!(joined.contains("<input"));
        assert!(joined.contains(r#"type="checkbox""#));
        assert!(joined.contains("checked"));
    }

    #[test]
    fn test_incremental_abbr_cache_reuse_and_eviction() {
        let src1 = "*[API]: App Interface\n\nParagraph one with API.\n\nParagraph two.";
        let initial = render_full("abbr_cache_doc", src1);
        assert_eq!(initial.len(), 3);

        // Editing only the second paragraph should reuse block 1 (containing API) and block 0
        let src2 = "*[API]: App Interface\n\nParagraph one with API.\n\nParagraph two updated.";
        let changed = render_changed_blocks("abbr_cache_doc", src2);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].index, 2);

        // Changing the abbreviation definition must invalidate and re-render all blocks
        let src3 = "*[API]: Application Interface\n\nParagraph one with API.\n\nParagraph two updated.";
        let all_changed = render_changed_blocks("abbr_cache_doc", src3);
        assert_eq!(all_changed.len(), 3);

        clear_doc_cache("abbr_cache_doc");
    }
}
