// SPDX-License-Identifier: GPL-3.0-or-later

//! HTML sanitising and plain text extraction.
//!
//! Notes are edited as rich text (HTML) inside a web view. Content can come
//! from untrusted sources (clipboard, imported files) and is later rendered
//! again, so every body is passed through a strict **allow-list** sanitiser
//! before it is written to the database. Scripts, event handlers, `style`
//! attributes, iframes, forms and dangerous URL schemes are removed. This is
//! the main defence against stored cross-site scripting; the strict Content
//! Security Policy of the web view is the second line of defence.

use std::collections::{HashMap, HashSet};

/// Tags that are allowed in a note body.
const ALLOWED_TAGS: &[&str] = &[
    "p", "br", "div", "span", "b", "strong", "i", "em", "u", "s", "strike", "sub", "sup",
    "mark", "code", "pre", "blockquote", "h1", "h2", "h3", "h4", "ul", "ol", "li", "hr", "a",
    "table", "thead", "tbody", "tr", "th", "td", "img", "input", "label",
];

/// Removes everything that is not explicitly allowed from `html`.
///
/// Allowed in addition to the tags above:
/// * `href` on links (only `http`, `https` and `mailto`); links get
///   `rel="noopener noreferrer"`,
/// * `src`/`alt` on images (only embedded `data:` images; remote images are
///   blocked to prevent tracking pixels),
/// * `type`/`checked`/`disabled` on `input` (used for checklists),
/// * a `data-checked` attribute and a small set of CSS class names.
pub fn sanitize_html(html: &str) -> String {
    let tags: HashSet<&str> = ALLOWED_TAGS.iter().copied().collect();

    let mut tag_attrs: HashMap<&str, HashSet<&str>> = HashMap::new();
    tag_attrs.insert("a", ["href", "title"].into_iter().collect());
    tag_attrs.insert("img", ["src", "alt", "width", "height"].into_iter().collect());
    tag_attrs.insert("input", ["type", "checked", "disabled"].into_iter().collect());
    tag_attrs.insert("li", ["data-checked"].into_iter().collect());
    tag_attrs.insert("ul", ["data-type"].into_iter().collect());
    tag_attrs.insert("td", ["colspan", "rowspan"].into_iter().collect());
    tag_attrs.insert("th", ["colspan", "rowspan"].into_iter().collect());

    // Only the classes the editor itself creates survive.
    let mut classes: HashMap<&str, HashSet<&str>> = HashMap::new();
    classes.insert("ul", ["checklist"].into_iter().collect());
    classes.insert("li", ["checked"].into_iter().collect());
    classes.insert("span", ["hl-yellow", "hl-green", "hl-blue", "hl-pink", "hl-orange"].into_iter().collect());
    classes.insert("mark", ["hl-yellow", "hl-green", "hl-blue", "hl-pink", "hl-orange"].into_iter().collect());

    ammonia::Builder::default()
        .tags(tags)
        .tag_attributes(tag_attrs)
        .allowed_classes(classes)
        .url_schemes(["http", "https", "mailto", "data"].into_iter().collect())
        .link_rel(Some("noopener noreferrer"))
        // Restrict `data:` URLs to raster images; ammonia calls this filter
        // for every URL attribute.
        .attribute_filter(|element, attribute, value| match (element, attribute) {
            ("img", "src") => {
                let ok = ["data:image/png;", "data:image/jpeg;", "data:image/gif;", "data:image/webp;"]
                    .iter()
                    .any(|p| value.starts_with(p));
                ok.then(|| value.into())
            }
            ("a", "href") if value.trim_start().to_ascii_lowercase().starts_with("data:") => None,
            ("input", "type") => (value == "checkbox").then(|| value.into()),
            _ => Some(value.into()),
        })
        .clean(html)
        .to_string()
}

/// Converts (sanitised) HTML into plain text for previews and the search
/// index. Block level elements become line breaks, entities are decoded and
/// runs of white space are collapsed.
///
/// This is a small, dependency free state machine. It never has to be a
/// perfect HTML parser because its input was already normalised by
/// [`sanitize_html`].
pub fn html_to_text(html: &str) -> String {
    const BLOCK: &[&str] = &[
        "p", "div", "br", "li", "h1", "h2", "h3", "h4", "tr", "blockquote", "pre", "hr",
    ];
    let mut out = String::with_capacity(html.len());
    let mut chars = html.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' => {
                // Read the tag name to decide whether it starts a new line.
                let mut tag = String::new();
                for t in chars.by_ref() {
                    if t == '>' {
                        break;
                    }
                    tag.push(t);
                }
                let name: String = tag
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect::<String>()
                    .to_ascii_lowercase();
                if BLOCK.contains(&name.as_str()) {
                    out.push('\n');
                }
            }
            '&' => {
                let mut entity = String::new();
                while let Some(&n) = chars.peek() {
                    if n == ';' || entity.len() > 8 {
                        break;
                    }
                    entity.push(n);
                    chars.next();
                }
                if chars.peek() == Some(&';') {
                    chars.next();
                }
                out.push_str(match entity.as_str() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "#39" | "apos" => "'",
                    "nbsp" => " ",
                    _ => " ",
                });
            }
            _ => out.push(c),
        }
    }
    // Collapse white space per line and drop empty lines.
    out.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns at most `max` characters of `text` on a single line, appending an
/// ellipsis when truncated. Works on characters, never splits UTF-8.
pub fn preview(text: &str, max: usize) -> String {
    let single_line = text.replace('\n', " ");
    if single_line.chars().count() <= max {
        single_line
    } else {
        let mut s: String = single_line.chars().take(max).collect();
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_scripts_and_handlers() {
        let dirty = r#"<p onclick="alert(1)">Hi<script>alert(2)</script></p><img src="x" onerror="alert(3)">"#;
        let clean = sanitize_html(dirty);
        assert!(!clean.contains("script"));
        assert!(!clean.contains("onclick"));
        assert!(!clean.contains("onerror"));
        assert!(clean.contains("Hi"));
    }

    #[test]
    fn blocks_javascript_urls_and_remote_images() {
        let clean = sanitize_html(r#"<a href="javascript:alert(1)">x</a><img src="https://tracker.example/p.gif">"#);
        assert!(!clean.contains("javascript"));
        assert!(!clean.contains("tracker"));
    }

    #[test]
    fn keeps_checklists_and_formatting() {
        let html = r#"<ul class="checklist"><li class="checked" data-checked="true">Milk</li></ul><b>bold</b>"#;
        let clean = sanitize_html(html);
        assert!(clean.contains(r#"class="checklist""#));
        assert!(clean.contains(r#"class="checked""#));
        assert!(clean.contains("<b>bold</b>"));
    }

    #[test]
    fn keeps_embedded_png() {
        let clean = sanitize_html(r#"<img src="data:image/png;base64,AAAA">"#);
        assert!(clean.contains("data:image/png;base64,AAAA"));
        let svg = sanitize_html(r#"<img src="data:image/svg+xml;base64,AAAA">"#);
        assert!(!svg.contains("svg"));
    }

    #[test]
    fn extracts_text() {
        let t = html_to_text("<h1>Title</h1><p>Hello&nbsp;<b>World</b> &amp; more</p><ul><li>a</li><li>b</li></ul>");
        assert_eq!(t, "Title\nHello World & more\na\nb");
    }

    #[test]
    fn preview_truncates_on_char_boundary() {
        assert_eq!(preview("äöüß", 2), "äö…");
        assert_eq!(preview("a\nb", 10), "a b");
    }
}
