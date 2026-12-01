use ammonia::Builder;
use once_cell::sync::Lazy;

static SANITIZER: Lazy<Builder<'static>> = Lazy::new(|| {
    let mut builder = Builder::default();
    builder
        // Allow all standard safe tags
        .add_tags(&[
            "details", "summary", "kbd", "mark", "sub", "sup", "s", "del", "ins",
        ])
        // Allow class and data attributes broadly (needed for syntax highlighting and line refs)
        .add_generic_attributes(&["class", "id", "style", "data-line-start", "data-line-end"])
        // Allow checked attribute on input (task list checkboxes)
        .add_tag_attributes("input", &["type", "checked", "disabled"])
        // Allow href, target, and title on anchors (ammonia manages `rel` via link_rel)
        .add_tag_attributes("a", &["href", "target", "title"])
        // Allow src and alt on images
        .add_tag_attributes("img", &["src", "alt", "title", "width", "height"])
        // Allow code language metadata
        .add_tag_attributes("code", &["class"])
        .add_tag_attributes("pre", &["class", "style"])
        // Allow span for syntax highlighting colors
        .add_tag_attributes("span", &["style", "class"]);
    builder
});

/// Sanitize HTML: strip scripts, event handlers, and disallowed tags.
pub fn sanitize(html: &str) -> String {
    SANITIZER.clean(html).to_string()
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
}
