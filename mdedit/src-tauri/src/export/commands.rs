use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::command;

use crate::fs::atomic_write;
use crate::render::render_full;

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportRequest {
    pub doc_id: String,
    pub source: String,
    pub output_path: String,
    pub title: String,
    /// "github" or "serif"
    pub style: Option<String>,
}

/// Expand `<nav class="markdown-toc" data-toc="true"></nav>` placeholders from rendered HTML headings.
fn expand_toc_placeholders(html: &str) -> String {
    if !html.contains(r#"data-toc="true""#) {
        return html.to_string();
    }
    let re_heading = match regex::Regex::new(r#"<h([1-6])\s+id="([^"]+)"[^>]*>(.*?)</h[1-6]>"#) {
        Ok(r) => r,
        Err(_) => return html.to_string(),
    };
    let re_tags = regex::Regex::new(r"<[^>]+>").ok();

    let mut toc_items = String::from(r#"<nav class="markdown-toc" data-toc="true"><div class="toc-title">Table of Contents</div><ul class="toc-list">"#);
    for caps in re_heading.captures_iter(html) {
        let level: usize = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(1);
        let id = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let raw_inner = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        // Strip heading anchor link & tags
        let stripped_anchor = raw_inner
            .split(r#"<a class="heading-anchor""#)
            .next()
            .unwrap_or(raw_inner);
        let text = match &re_tags {
            Some(rt) => rt.replace_all(stripped_anchor, "").into_owned(),
            None => stripped_anchor.to_string(),
        };
        toc_items.push_str(&format!(
            r##"<li class="toc-level-{level}"><a href="#{id}">{text}</a></li>"##,
            level = level,
            id = id,
            text = text.trim()
        ));
    }
    toc_items.push_str("</ul></nav>");
    html.replace(r#"<nav class="markdown-toc" data-toc="true"></nav>"#, &toc_items)
}

/// Render a Markdown document into an HTML body fragment for clipboard copy.
#[command]
pub fn render_html_body(doc_id: String, source: String) -> Result<String, String> {
    let stripped = strip_front_matter(&source);
    let blocks = render_full(&doc_id, stripped);
    let body: String = blocks.iter().map(|b| b.html.as_str()).collect();
    Ok(expand_toc_placeholders(&body))
}

/// Export the document as a standalone offline HTML file.
/// All styles are embedded inline; no network calls needed to view it.
#[command]
pub fn export_html(req: ExportRequest) -> Result<(), String> {
    // Strip YAML front matter before rendering
    let source = strip_front_matter(&req.source);

    let blocks = render_full(&req.doc_id, source);
    let raw_body: String = blocks.iter().map(|b| b.html.as_str()).collect();
    let body = expand_toc_placeholders(&raw_body);

    let style = req.style.as_deref().unwrap_or("github");
    let body_class = if style == "serif" {
        "markdown-body serif"
    } else {
        "markdown-body"
    };

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>{title}</title>
<style>
{css}
</style>
</head>
<body class="{body_class}">
{body}
</body>
</html>"#,
        title = html_escape(&req.title),
        css = embedded_css(style),
        body_class = body_class,
        body = body,
    );

    atomic_write(Path::new(&req.output_path), &html).map_err(|e| e.to_string())?;
    Ok(())
}

/// Strip YAML front matter (---\n...\n---) from the top of a document.
pub fn strip_front_matter(source: &str) -> &str {
    if !source.starts_with("---") {
        return source;
    }
    // Find closing ---
    let after_first = &source[3..];
    if let Some(pos) = after_first.find("\n---") {
        let end = 3 + pos + 4; // skip past the closing ---
        // Skip one newline after the closing ---
        let rest = &source[end..];
        if rest.starts_with('\n') {
            &source[end + 1..]
        } else {
            rest
        }
    } else {
        source
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn embedded_css(style: &str) -> &'static str {
    if style == "serif" {
        SERIF_CSS
    } else {
        GITHUB_CSS
    }
}

const GITHUB_CSS: &str = r#"
*, *::before, *::after { box-sizing: border-box; }
body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  font-size: 16px; line-height: 1.6; color: #24292e;
  background: #fff; max-width: 860px; margin: 40px auto; padding: 0 24px;
}
h1,h2,h3,h4,h5,h6 {
  margin-top: 24px; margin-bottom: 16px; font-weight: 600; line-height: 1.25;
  border-bottom: 1px solid #eaecef; padding-bottom: .3em;
}
h1{font-size:2em}h2{font-size:1.5em}h3{font-size:1.25em}
p{margin-top:0;margin-bottom:16px}
a{color:#0366d6;text-decoration:none}a:hover{text-decoration:underline}
code{font-family:"SFMono-Regular",Consolas,"Liberation Mono",Menlo,monospace;
  font-size:85%;background:rgba(27,31,35,.05);border-radius:3px;padding:.2em .4em}
pre{background:#f6f8fa;border-radius:3px;font-size:85%;line-height:1.45;overflow:auto;padding:16px;margin-bottom:16px}
pre code{background:transparent;padding:0;font-size:100%}
blockquote{border-left:4px solid #dfe2e5;color:#6a737d;margin:0 0 16px;padding:0 1em}
table{border-collapse:collapse;width:100%;margin-bottom:16px}
th,td{border:1px solid #dfe2e5;padding:6px 13px}
th{background:#f6f8fa;font-weight:600}
tr:nth-child(even){background:#f6f8fa}
img{max-width:100%}
ul,ol{margin-bottom:16px;padding-left:2em}
li{margin-top:.25em}
hr{border:0;border-top:1px solid #eaecef;margin:24px 0}
input[type="checkbox"]{margin-right:.5em}
ul:has(>li>input[type="checkbox"]),ol:has(>li>input[type="checkbox"]){padding-left:.45em}
li:has(>input[type="checkbox"]),.task-list-item{list-style:none}
del{text-decoration:line-through;color:#6a737d}
.heading-anchor{margin-left:.4em;opacity:.25;text-decoration:none;font-weight:400}
h1:hover .heading-anchor,h2:hover .heading-anchor,h3:hover .heading-anchor{opacity:.85}
.callout{border-left:4px solid #0969da;background:#f0f6fc;border-radius:6px;padding:12px 16px;margin:0 0 16px}
.callout-tip{border-left-color:#1a7f37;background:#dafbe1}
.callout-important{border-left-color:#8250df;background:#fbefff}
.callout-warning{border-left-color:#9a6700;background:#fff8c5}
.callout-caution{border-left-color:#cf222e;background:#ffebe9}
.callout-title{margin:0 0 6px;font-weight:700;font-size:.9em}
.callout>:last-child{margin-bottom:0}
.markdown-toc{background:#f6f8fa;border:1px solid #eaecef;border-radius:6px;padding:12px 16px;margin:0 0 16px}
.toc-title{font-weight:600;margin-bottom:6px;font-size:.9em}
.toc-list{list-style:none;margin:0;padding:0}
.toc-level-2{padding-left:14px}.toc-level-3{padding-left:28px}.toc-level-4{padding-left:42px}
"#;

const SERIF_CSS: &str = r#"
*, *::before, *::after { box-sizing: border-box; }
body {
  font-family: Georgia, "Times New Roman", Times, serif;
  font-size: 18px; line-height: 1.75; color: #222;
  background: #fff; max-width: 680px; margin: 48px auto; padding: 0 24px;
}
h1,h2,h3,h4,h5,h6 {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  margin-top: 32px; margin-bottom: 16px; font-weight: 700; line-height: 1.2;
}
h1{font-size:2em}h2{font-size:1.5em}h3{font-size:1.2em}
p{margin-top:0;margin-bottom:20px}
a{color:#005cc5}
code{font-family:Consolas,monospace;font-size:85%;background:#f4f4f4;border-radius:3px;padding:.15em .35em}
pre{background:#f4f4f4;border-radius:4px;padding:16px;overflow:auto;margin-bottom:20px;font-size:85%}
pre code{background:transparent;padding:0}
blockquote{border-left:3px solid #ccc;padding:0 1em;color:#555;margin:0 0 20px}
img{max-width:100%}
ul,ol{margin-bottom:20px;padding-left:2em}
hr{border:0;border-top:1px solid #ddd;margin:32px 0}
.heading-anchor{margin-left:.4em;opacity:.25;text-decoration:none;font-weight:400}
h1:hover .heading-anchor,h2:hover .heading-anchor,h3:hover .heading-anchor{opacity:.85}
.callout{border-left:4px solid #0969da;background:#f0f6fc;border-radius:6px;padding:12px 16px;margin:0 0 20px}
.callout-tip{border-left-color:#1a7f37;background:#dafbe1}
.callout-important{border-left-color:#8250df;background:#fbefff}
.callout-warning{border-left-color:#9a6700;background:#fff8c5}
.callout-caution{border-left-color:#cf222e;background:#ffebe9}
.callout-title{margin:0 0 6px;font-weight:700;font-size:.9em}
.callout>:last-child{margin-bottom:0}
.markdown-toc{background:#f8f8f8;border:1px solid #e5e5e5;border-radius:6px;padding:12px 16px;margin:0 0 20px}
.toc-title{font-weight:700;margin-bottom:6px;font-size:.9em}
.toc-list{list-style:none;margin:0;padding:0}
.toc-level-2{padding-left:14px}.toc-level-3{padding-left:28px}.toc-level-4{padding-left:42px}
"#;
