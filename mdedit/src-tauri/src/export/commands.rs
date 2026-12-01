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

/// Export the document as a standalone offline HTML file.
/// All styles are embedded inline; no network calls needed to view it.
#[command]
pub fn export_html(req: ExportRequest) -> Result<(), String> {
    // Strip YAML front matter before rendering
    let source = strip_front_matter(&req.source);

    let blocks = render_full(&req.doc_id, source);
    let body: String = blocks.iter().map(|b| b.html.as_str()).collect();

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
del{text-decoration:line-through;color:#6a737d}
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
"#;
