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
            "style",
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

/// Sanitize HTML: strip scripts, event handlers, and disallowed tags.
pub fn sanitize(html: &str) -> String {
    let cleaned = SANITIZER.clean(html).to_string();
    if cleaned.contains("<iframe") {
        cleaned.replace("<iframe", r#"<iframe sandbox="allow-scripts allow-same-origin""#)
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
        assert!(result.contains(r#"sandbox="allow-scripts allow-same-origin""#));
    }

    #[test]
    fn test_allows_task_checkbox_input() {
        let result = sanitize(r#"<ul><li><input type="checkbox" checked="" disabled=""/> Done</li></ul>"#);
        assert!(result.contains(r#"<input type="checkbox""#));
        assert!(result.contains("checked"));
    }
}
