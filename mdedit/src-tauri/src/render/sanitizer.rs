use ammonia::Builder;
use once_cell::sync::Lazy;

static SANITIZER: Lazy<Builder<'static>> = Lazy::new(|| {
    let mut builder = Builder::default();
    builder
        // Allow all standard safe tags
        .add_tags(&[
            "input", "details", "summary", "kbd", "mark", "sub", "sup", "s", "del", "ins", "nav",
            "abbr", "dl", "dt", "dd", "video", "audio", "source", "iframe", "figure", "figcaption",
        ])
        // Allow class and data attributes broadly (needed for syntax highlighting, line refs, callouts, TOC, wiki-links)
        .add_generic_attributes(&[
            "class",
            "id",
            "title",
            "aria-label",
            "data-line-start",
            "data-line-end",
            "data-callout",
            "data-toc",
            "data-wikilink",
            "data-tex",
        ])
        // Allow checked attribute on input (task list checkboxes)
        .add_tag_attributes("input", &["type", "checked", "disabled"])
        // Allow href, target, and title on anchors (ammonia manages `rel` via link_rel)
        .add_tag_attributes("a", &["href", "target", "title"])
        // Allow src and alt on images
        .add_tag_attributes("img", &["src", "alt", "title", "width", "height"])
        // Allow embedded media with safe controls
        .add_tag_attributes("video", &["src", "controls", "width", "height", "poster", "preload"])
        .add_tag_attributes("audio", &["src", "controls", "preload"])
        .add_tag_attributes("source", &["src", "type"])
        .add_tag_attributes("iframe", &["src", "title", "width", "height", "allowfullscreen"])
        .add_tag_attributes("details", &["open"])
        // Allow code language metadata
        .add_tag_attributes("code", &["class"])
        .add_tag_attributes("pre", &["class", "style"])
        // Allow span for syntax highlighting colors
        .add_tag_attributes("span", &["style", "class"]);
    builder
});

fn is_safe_iframe_src(raw_url: &str) -> bool {
    let decoded = raw_url
        .trim()
        .replace("&amp;", "&")
        .replace("&#x3a;", ":")
        .replace("&#58;", ":");
    let trimmed = decoded.trim_start_matches(|c: char| c.is_control() || c.is_whitespace());
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("asset://")
        || lower.starts_with("https://asset.localhost/")
    {
        return true;
    }
    // Allow relative paths that don't specify a protocol scheme or protocol-relative host
    if lower.starts_with("//") {
        return false;
    }
    let prefix_end = lower.find(['/', '?', '#']).unwrap_or(lower.len());
    !lower[..prefix_end].contains(':')
}

fn sanitize_iframe_tag(tag_body: &str) -> String {
    let bytes = tag_body.as_bytes();
    let mut i = 0;
    let mut attrs = Vec::new();
    let mut self_closing = false;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'/' {
            self_closing = true;
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = &tag_body[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }

        let mut value: Option<&str> = None;
        let mut raw_token_end = i;
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value = Some(&tag_body[val_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
                raw_token_end = i;
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
                    i += 1;
                }
                value = Some(&tag_body[val_start..i]);
                raw_token_end = i;
            }
        }

        let lower_name = name.to_ascii_lowercase();
        if lower_name == "sandbox" {
            continue;
        }
        if lower_name == "src" {
            if let Some(src_val) = value {
                if !is_safe_iframe_src(src_val) {
                    continue;
                }
            } else {
                continue;
            }
        }
        attrs.push(tag_body[name_start..raw_token_end].trim().to_string());
    }

    attrs.push(r#"sandbox="allow-downloads""#.to_string());
    if self_closing {
        format!("<iframe {} />", attrs.join(" "))
    } else {
        format!("<iframe {}>", attrs.join(" "))
    }
}

fn sanitize_iframes(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 32);
    let mut rest = html;
    while let Some(pos) = rest.find("<iframe") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 7..];
        let is_iframe_tag = after
            .as_bytes()
            .first()
            .map(|b| b.is_ascii_whitespace() || *b == b'>')
            .unwrap_or(false);
        if !is_iframe_tag {
            out.push_str("<iframe");
            rest = after;
            continue;
        }
        if let Some(close_idx) = after.find('>') {
            let tag_body = &after[..close_idx];
            out.push_str(&sanitize_iframe_tag(tag_body));
            rest = &after[close_idx + 1..];
        } else {
            out.push_str("<iframe");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Sanitize HTML: strip scripts, event handlers, and disallowed tags.
pub fn sanitize(html: &str) -> String {
    let cleaned = SANITIZER.clean(html).to_string();
    if cleaned.contains("<iframe") {
        sanitize_iframes(&cleaned)
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strips_script() {
        let result = sanitize("<script>alert(1)</script><p>hello</p>");
        assert!(!result.contains("<script"), "script tag must be stripped");
        assert!(result.contains("<p>hello</p>"));
    }

    #[test]
    fn test_strips_onclick() {
        let result = sanitize(r##"<a href="#" onclick="evil()">click</a>"##);
        assert!(!result.contains("onclick"));
    }

    #[test]
    fn test_allows_code_class() {
        let result = sanitize(r#"<pre class="code-block language-rust"><code>fn main(){}</code></pre>"#);
        assert!(result.contains("code-block"));
    }

    #[test]
    fn test_allows_callout_and_heading_anchor() {
        let result = sanitize(
            r##"<div class="callout callout-note" data-callout="note"><p class="callout-title">Note</p><p>Body</p></div><h2 id="hello">Hello<a class="heading-anchor" href="#hello" aria-label="Link to heading">#</a></h2><nav class="markdown-toc" data-toc="true"></nav>"##,
        );
        assert!(result.contains(r#"data-callout="note""#));
        assert!(result.contains(r#"id="hello""#));
        assert!(result.contains(r##"href="#hello""##));
        assert!(result.contains("<nav"));
        assert!(result.contains(r#"data-toc="true""#));
    }

    #[test]
    fn test_sandboxes_iframe() {
        let result = sanitize(r#"<iframe src="https://example.com"></iframe>"#);
        assert!(result.contains(r#"sandbox="allow-downloads""#));
        assert!(!result.contains("allow-same-origin"));
        assert!(!result.contains("allow-scripts"));
        assert!(result.contains(r#"src="https://example.com""#));
    }

    #[test]
    fn test_strips_unsafe_iframe_src_and_generic_style() {
        let blocked = sanitize(r#"<iframe src="javascript:alert(1)"></iframe><iframe src="http://insecure.local"></iframe><iframe src="data:text/html,<script>1</script>"></iframe>"#);
        assert!(!blocked.contains("javascript:"));
        assert!(!blocked.contains("http://insecure.local"));
        assert!(!blocked.contains("data:text/html"));

        let styled = sanitize(r#"<div style="position:fixed;inset:0">x</div><span style="color:#fff">ok</span>"#);
        assert!(!styled.contains("position:fixed"));
        assert!(styled.contains(r#"<span style="color:#fff">"#));
    }

    #[test]
    fn test_allows_task_checkbox_input() {
        let result = sanitize(r#"<ul><li><input type="checkbox" checked="" disabled=""/> Done</li></ul>"#);
        assert!(result.contains(r#"<input type="checkbox""#));
        assert!(result.contains("checked"));
    }
}
