use once_cell::sync::Lazy;
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::html::{styled_line_to_highlighted_html, IncludeBackground};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

static SYNTAX_SET: Lazy<SyntaxSet> = Lazy::new(SyntaxSet::load_defaults_nonewlines);
static THEME_SET: Lazy<ThemeSet> = Lazy::new(ThemeSet::load_defaults);

/// Highlight a code block and return an HTML string wrapped in <pre><code>.
/// Falls back to plain <pre><code> if the language is not found.
pub fn highlight_code(code: &str, lang: &str) -> String {
    let syntax = if lang.is_empty() {
        None
    } else {
        SYNTAX_SET.find_syntax_by_token(lang)
    };

    let syntax = match syntax {
        Some(s) => s,
        None => {
            // No syntax found — return escaped plain text
            let escaped = html_escape(code);
            return format!(
                r#"<pre class="code-block language-{}"><code>{}</code></pre>"#,
                html_attr_escape(lang),
                escaped
            );
        }
    };

    // Use a dark theme by default (will be overridden by CSS in practice)
    let theme = &THEME_SET.themes["base16-ocean.dark"];
    let mut highlighter = HighlightLines::new(syntax, theme);

    let mut output = String::new();
    output.push_str(&format!(
        r#"<pre class="code-block language-{}" style="background:transparent"><code>"#,
        html_attr_escape(lang)
    ));

    for line in LinesWithEndings::from(code) {
        let ranges: Vec<_> = highlighter
            .highlight_line(line, &SYNTAX_SET)
            .unwrap_or_default();
        let highlighted =
            styled_line_to_highlighted_html(&ranges[..], IncludeBackground::No)
                .unwrap_or_else(|_| html_escape(line));
        output.push_str(&highlighted);
    }

    output.push_str("</code></pre>");
    output
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn html_attr_escape(s: &str) -> String {
    s.replace('"', "&quot;").replace('\'', "&#39;")
}
